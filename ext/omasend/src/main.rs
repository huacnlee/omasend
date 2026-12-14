#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "ios")]
use nsh_platform_ios as platform;
#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

#[cfg(not(any(target_os = "ios", target_os = "android")))]
fn main() -> std::process::ExitCode {
    if std::env::args()
        .skip(1)
        .any(|arg| arg == "--version" || arg == "-V")
    {
        println!("omasend {}", env!("CARGO_PKG_VERSION"));
        return std::process::ExitCode::SUCCESS;
    }
    #[cfg(target_os = "linux")]
    if let Err(error) = omasend::tray::configure() {
        eprintln!("omasend: {error}");
        return std::process::ExitCode::from(2);
    }
    omasend::diagnostics::init();
    let interface = match omasend::interface() {
        Ok(interface) => interface,
        Err(error) => {
            eprintln!("omasend: {error:#}");
            return std::process::ExitCode::FAILURE;
        }
    };
    platform::set_ui_sets(omasend::ui_sets());
    let executable = std::env::current_exe();
    let status = platform::run_app(
        platform::AppSource::Bundle(interface),
        platform::AppOptions {
            title: "Omasend".into(),
            size: (840, 630),
            #[cfg(target_os = "macos")]
            keep_alive_on_close: true,
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            app_id: "omasend".into(),
            ..Default::default()
        },
    );
    if omasend::updates::RESTART_REQUESTED.swap(false, std::sync::atomic::Ordering::SeqCst) {
        let result = executable
            .map_err(anyhow::Error::from)
            .and_then(|path| omasend::updates::install::restart(&path));
        if let Err(error) = result {
            tracing::error!(%error, "Could not restart Omasend");
            return std::process::ExitCode::FAILURE;
        }
    }
    std::process::Termination::report(status)
}

#[cfg(target_os = "ios")]
fn main() -> ! {
    omasend::diagnostics::init();
    platform::set_ui_sets(omasend::ui_sets());
    let interface = omasend::interface().expect("Omasend's interface is built in");
    platform::run_app(platform::AppSource::Bundle(interface), Default::default())
}

// Android launches the NSH library from its Activity.
#[cfg(target_os = "android")]
fn main() {}
