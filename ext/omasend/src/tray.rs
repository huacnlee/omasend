//! Linux desktop tray launch options and StatusNotifier host detection.

use nsh_platform_linux::gtk4::{gio, glib::prelude::ToVariant};
use std::{ffi::OsStr, sync::OnceLock};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    #[default]
    Disabled,
    Visible,
    Hidden,
}

static MODE: OnceLock<Mode> = OnceLock::new();

fn requested(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Result<Mode, &'static str> {
    let mut tray = false;
    let mut hidden = false;
    for arg in args {
        match arg.as_ref() {
            arg if arg == "--tray" => tray = true,
            arg if arg == "--hidden" => hidden = true,
            _ => {}
        }
    }
    match (tray, hidden) {
        (false, false) => Ok(Mode::Disabled),
        (true, false) => Ok(Mode::Visible),
        (true, true) => Ok(Mode::Hidden),
        (false, true) => Err("--hidden requires --tray. Use omasend --tray --hidden."),
    }
}

/// Reads the GUI executable's options before it starts the interface.
pub fn configure() -> Result<(), &'static str> {
    let requested = requested(std::env::args_os().skip(1))?;
    MODE.get_or_init(|| {
        if requested != Mode::Disabled && !host_available() {
            eprintln!("omasend: no system tray host is available; opening normally");
            return Mode::Disabled;
        }
        requested
    });
    Ok(())
}

pub(crate) fn mode() -> Mode {
    MODE.get().copied().unwrap_or_default()
}

/// The watcher may be running before a panel has registered as its host.
pub(crate) fn host_available() -> bool {
    let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) else {
        return false;
    };
    let watcher = "org.kde.StatusNotifierWatcher";
    bus.call_sync(
        Some(watcher),
        "/StatusNotifierWatcher",
        "org.freedesktop.DBus.Properties",
        "Get",
        Some(&(watcher, "IsStatusNotifierHostRegistered").to_variant()),
        None,
        gio::DBusCallFlags::NO_AUTO_START,
        500,
        gio::Cancellable::NONE,
    )
    .ok()
    .and_then(|reply| reply.try_child_value(0))
    .and_then(|value| value.as_variant())
    .and_then(|value| value.get::<bool>())
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::{Mode, requested};

    #[test]
    fn tray_start_requires_explicit_opt_in() {
        assert_eq!(requested(["--version"]), Ok(Mode::Disabled));
        assert_eq!(requested(["--tray"]), Ok(Mode::Visible));
        assert_eq!(requested(["--hidden", "--tray"]), Ok(Mode::Hidden));
        assert_eq!(requested(["--tray", "--hidden"]), Ok(Mode::Hidden));
        assert!(
            requested(["--hidden"])
                .unwrap_err()
                .contains("--tray --hidden")
        );
    }
}
