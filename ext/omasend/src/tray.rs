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

fn requested(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Mode {
    let mut mode = Mode::Disabled;
    for arg in args {
        match arg.as_ref() {
            arg if arg == "--hidden" => return Mode::Hidden,
            arg if arg == "--tray" => mode = Mode::Visible,
            _ => {}
        }
    }
    mode
}

/// Reads the GUI executable's options before it starts the interface.
pub fn configure() {
    MODE.get_or_init(|| {
        let mode = requested(std::env::args_os().skip(1));
        if mode != Mode::Disabled && !host_available() {
            eprintln!("omasend: no system tray host is available; opening normally");
            return Mode::Disabled;
        }
        mode
    });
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
    fn tray_start_is_opt_in_and_hidden_takes_precedence() {
        assert_eq!(requested(["--version"]), Mode::Disabled);
        assert_eq!(requested(["--tray"]), Mode::Visible);
        assert_eq!(requested(["--hidden"]), Mode::Hidden);
        assert_eq!(requested(["--hidden", "--tray"]), Mode::Hidden);
        assert_eq!(requested(["--tray", "--hidden"]), Mode::Hidden);
    }
}
