//! The device's LocalSend identity, kept across launches.
//!
//! Peers know a device by its certificate's fingerprint: LocalSend favorites
//! and the pinned connections of a running peer both rely on it. A fresh
//! certificate on every launch made Omasend a new device each time it opened.
use anyhow::{Context, Result, ensure};
use localsend::crypto::cert::{
    SelfSignedCert, fingerprint_from_cert_der, generate_self_signed, verify_cert_from_pem,
};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, SubjectPublicKeyInfoDer, pem::PemObject};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
struct Stored {
    private_key_pem: String,
    public_key_pem: String,
    certificate_pem: String,
}

/// Where the desktop and mobile apps keep their identity.
pub fn default_path() -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join("omasend/identity.json"))
}

/// The identity stored at `path`, or a new one saved there. Without a path, or
/// when the stored one cannot be used, a new identity still lets the app run.
pub(crate) fn load_or_create(path: Option<&Path>) -> Result<SelfSignedCert> {
    let Some(path) = path else {
        return generate_self_signed();
    };
    match read(path) {
        Ok(identity) => return Ok(identity),
        Err(error)
            if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|error| error.kind() == std::io::ErrorKind::NotFound) => {}
        Err(error) if error.downcast_ref::<std::io::Error>().is_some() => {
            tracing::warn!(%error, path = %path.display(), "Could not read the device identity; using a temporary one for this launch");
            return generate_self_signed();
        }
        Err(error) => {
            tracing::warn!(%error, path = %path.display(), "Replacing an unusable device identity");
        }
    }
    let identity = generate_self_signed()?;
    if let Err(error) = write(path, &identity) {
        tracing::warn!(%error, "Could not save the device identity; it changes on the next launch");
    }
    Ok(identity)
}

fn read(path: &Path) -> Result<SelfSignedCert> {
    let bytes = std::fs::read(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = std::fs::metadata(path)
            && (metadata.permissions().mode() & 0o077) != 0
            && let Err(error) =
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
        {
            tracing::warn!(%error, path = %path.display(), "Could not make the device identity private");
        }
    }
    let stored: Stored =
        serde_json::from_slice(&bytes).context("The stored device identity is not valid JSON")?;
    // The certificate is valid, signed and holds the stored public key...
    verify_cert_from_pem(stored.certificate_pem.clone(), Some(&stored.public_key_pem))?;
    // ...which belongs to the stored private key, or TLS would fail to start.
    let key = PrivateKeyDer::from_pem_slice(stored.private_key_pem.as_bytes())?;
    let signer = rustls::crypto::ring::sign::any_supported_type(&key)?;
    let public = SubjectPublicKeyInfoDer::from_pem_slice(stored.public_key_pem.as_bytes())?;
    ensure!(
        signer
            .public_key()
            .is_some_and(|derived| derived.as_ref() == public.as_ref()),
        "The stored private key does not match the certificate"
    );
    let certificate = CertificateDer::from_pem_slice(stored.certificate_pem.as_bytes())?;
    Ok(SelfSignedCert {
        fingerprint: fingerprint_from_cert_der(&certificate),
        private_key_pem: stored.private_key_pem,
        public_key_pem: stored.public_key_pem,
        certificate_pem: stored.certificate_pem,
    })
}

/// Replaces the file in one step; it is created readable by its owner only.
fn write(path: &Path, identity: &SelfSignedCert) -> Result<()> {
    let parent = path.parent().context("Identity path has no directory")?;
    std::fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer(
        &mut file,
        &Stored {
            private_key_pem: identity.private_key_pem.clone(),
            public_key_pem: identity.public_key_pem.clone(),
            certificate_pem: identity.certificate_pem.clone(),
        },
    )?;
    file.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_identity_survives_a_restart() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("config/omasend/identity.json");
        let first = load_or_create(Some(&path)).unwrap();
        let second = load_or_create(Some(&path)).unwrap();
        assert_eq!(first.fingerprint, second.fingerprint);
        assert_eq!(first.certificate_pem, second.certificate_pem);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o077, 0, "the private key must stay private");
        }
    }

    #[test]
    fn an_unusable_identity_is_replaced() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("identity.json");
        let original = load_or_create(Some(&path)).unwrap();
        // Another device's key under this certificate.
        let other = generate_self_signed().unwrap();
        let mut stored: Stored = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        stored.private_key_pem = other.private_key_pem;
        std::fs::write(&path, serde_json::to_vec(&stored).unwrap()).unwrap();
        assert!(read(&path).is_err());
        let replaced = load_or_create(Some(&path)).unwrap();
        assert_ne!(replaced.fingerprint, original.fingerprint);
        assert_eq!(read(&path).unwrap().fingerprint, replaced.fingerprint);

        std::fs::write(&path, b"not json").unwrap();
        let again = load_or_create(Some(&path)).unwrap();
        assert_eq!(read(&path).unwrap().fingerprint, again.fingerprint);
    }

    #[test]
    fn the_fingerprint_is_the_one_peers_compute() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("identity.json");
        let generated = load_or_create(Some(&path)).unwrap();
        // generate_self_signed's own fingerprint, recomputed from the stored PEM.
        assert_eq!(read(&path).unwrap().fingerprint, generated.fingerprint);
    }

    #[cfg(unix)]
    #[test]
    fn a_readable_identity_file_is_made_private_and_kept() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("identity.json");
        let original = load_or_create(Some(&path)).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        let loaded = load_or_create(Some(&path)).unwrap();
        assert_eq!(loaded.fingerprint, original.fingerprint);
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}
