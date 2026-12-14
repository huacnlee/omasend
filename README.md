# Omasend

Copy, paste, and send to your other devices.

Omasend is a file-sharing app built for [Omarchy](https://omarchy.org),
and a native client for the [LocalSend](https://localsend.org) protocol. Send files,
folders, screenshots, recordings, and text over your local network — to Omasend or
to any LocalSend app — with no account or cloud upload. Available for Linux, macOS,
Windows, Android, and iOS.

<img width="2546" height="1402" alt="image" src="https://github.com/user-attachments/assets/d3d942e9-c8b1-4c45-aaf4-1b1508384adf" />

[Website](https://huacnlee.github.io/omasend/) · [Download](https://github.com/huacnlee/omasend/releases) · [Installation guide](docs/install.md)

**If this helps you, please [sponsor me](https://github.com/sponsors/huacnlee).**

## Install

Supports Linux x86_64 and ARM64, macOS 14+ (Apple Silicon and Intel), Windows x86_64, Android 9+ (ARM64 and x86_64), and iOS 15+.

**macOS / Linux**

```sh
curl -fsSL https://huacnlee.github.io/omasend/install.sh | sh
```

**Windows PowerShell**

```powershell
irm https://huacnlee.github.io/omasend/install.ps1 | iex
```

**mise**

```sh
mise use -g github:huacnlee/omasend
```

**Android**

Download `omasend-VERSION-android.apk` from the [latest release](https://github.com/huacnlee/omasend/releases/latest)
on your phone. Open the APK, allow **Install unknown apps → Allow from this source**
for your browser or file manager if prompted, then tap **Install**. To update,
install the newer APK over the existing app.

**iOS / iPhone**

Download `omasend-VERSION-aarch64-apple-ios-unsigned.ipa` from the
[latest release](https://github.com/huacnlee/omasend/releases/latest).
The IPA is unsigned and needs signing before installation; opening it in Files
will not install the app. Use [Sideloadly](https://sideloadly.io/) on macOS or
Windows, or [AltStore Classic](https://faq.altstore.io/altstore-classic), with your
Apple account. Follow the tool's setup instructions, import the IPA, and install
it on your connected iPhone. Enable **Settings → Privacy & Security → Developer Mode**
on iOS 16+ and trust your developer account under **Settings → General → VPN & Device Management**
when prompted. Free Apple accounts require refreshing the signature every seven days.
See the [step-by-step mobile installation guide](docs/install.md#ios--iphone).

On either phone, keep Omasend open and connect both devices to the same local
network. Allow Local Network access on iOS when prompted.

The installer selects the latest release for your device. For manual installation,
custom locations, mise on macOS, or removal, see the [installation guide](docs/install.md).

## Features

- **Share with nearby devices.** Connect to Omasend and [LocalSend](https://localsend.org) clients on the same network.
- **Paste or drop anything.** Add clipboard content, drag in files and folders, or use the file picker. Preview before sending.
- **Keep transfers local.** Content travels directly between devices over an encrypted connection. You choose which incoming transfers to accept.
- **Follow your transfers.** See progress and speed, cancel a transfer, and review the current session’s history. Received files never overwrite existing files; desktop downloads go to Downloads, and mobile files can be opened or shared from history.
- **Make it feel at home.** Follow your Omarchy theme, choose System, Light, or Dark appearance, and switch between English, 简体中文, and Português (Brasil).
- **Stay up to date on desktop.** Check for updates from the menu, install them in the app, and restart when your transfers are finished.

## Works with LocalSend

Omasend is a native client for the [LocalSend protocol](https://github.com/localsend/protocol),
so [LocalSend](https://localsend.org) on Android, iOS, macOS, Windows, or Linux appears as a nearby
device in Omasend, and Omasend appears in it. There is nothing to pair and no bridge in between.

- **Protocol.** Version 2.2, spoken through the
  [LocalSend Rust core](https://github.com/localsend/localsend) that also powers LocalSend itself.
- **Discovery.** UDP multicast on `224.0.0.167:53317`, and on the IPv6 group `ff12::fd3a:e420`.
  Omasend also probes the local IPv4 subnet, so a device that misses multicast still shows up.
- **Transfers.** HTTPS over TCP `53317`, with a certificate generated on first run and pinned by
  fingerprint. Omasend only talks to peers that announce HTTPS, and never falls back to plaintext.
- **Accepting.** Every incoming transfer waits for your confirmation. Omasend asks for no PIN, and
  cannot yet send to a device that requires one.

Keep both devices on the same network, and allow TCP and UDP port `53317` through the firewall.

## Send something

1. Open Omasend or [LocalSend](https://localsend.org) on your other device and connect both devices to the same network.
2. Paste content into Omasend, drag in files, or choose **Add files…**.
3. Select a nearby device, click **Send**, and accept the transfer on the receiving device.

Use `ctrl+v` to paste, `ctrl+o` to add files, and `enter` to send.
On macOS, `cmd+v` and `cmd+o` also work. Closing the macOS window keeps
Omasend available from the Dock; choose **Exit** to quit.

## Linux tray mode

Run `omasend --tray` to keep receiving after closing the window, or
`omasend --tray --hidden` to start the receiver with the window hidden.
`--hidden` requires `--tray`. Tray mode uses your desktop panel's
StatusNotifierItem tray on Wayland or X11. Without a tray host, Omasend opens
its normal window.

Click the tray icon or choose **Show Omasend** from its menu to reopen the
window. An incoming transfer brings the window back with the usual accept
and decline controls. Choose **Exit** from the tray or app menu to stop
receiving and quit.

## Migration status

The main application runs on Native Shell, with its Rust in an nshm. UI parity work is
still in progress; see [migration status and verification](docs/migration.md).
Some features described above remain to be restored in the new interface.

## Development and build

Built with [Native Shell](https://github.com/longbridge/nsh) 0.9 and the
[LocalSend Rust core](https://github.com/localsend/localsend).

The app follows NSH's [`ext/` layout](https://nsh.dev/docs/nshm#an-apps-own-rust-ext):

```text
App.tsx, src/        the interface, in TSX (desktop, mobile and terminal alike)
ext/omasend/         the app's Rust, an nshm: LocalSend client and state exported to
                     TSX as `omasend/native`, and the standalone desktop (omasend)
                     and terminal (omasend-tui) binaries, which embed the TSX bundle
nsh.json             "dependencies": { "omasend": { "path": "ext/omasend" } }
```

With a recent stable Rust toolchain and your platform’s development libraries,
build the pinned NSH CLI (0.9.0) once, then start the native development host,
which rebuilds on Rust source changes:

```sh
scripts/setup-nightly.sh
export PATH="$PWD/.nsh/bin:$PATH"
nsh dev
```

The standalone binaries embed the bundle `nsh build` writes; build it first and
name its directory in `OMASEND_BUNDLE`:

```sh
nsh build --release -o .nsh/interface
OMASEND_BUNDLE="$PWD/.nsh/interface" cargo build --manifest-path ext/omasend/Cargo.toml --release --bin omasend
```

The default target is the native host for your platform (AppKit on macOS, GTK on
Linux, Win32 on Windows). Run the Rust tests from the crate:

```sh
cargo test --manifest-path ext/omasend/Cargo.toml --features ui-tests --lib
```

For iPhone UI development, use the iOS simulator host:

```sh
nsh dev --target ios
```

With Xcode, the `aarch64-apple-ios` Rust target, an Apple Development certificate,
and a provisioning profile containing your iPhone, build and install with:

```sh
python3 scripts/ios.py --sign "Apple Development: …" \
  --profile /path/to/profile.mobileprovision --device YOUR_DEVICE_UDID
```

The script packages with NSH, adds the local network permission and Files access,
signs the app, and installs and launches it. The signed IPA is `.nsh/out/Omasend.ipa`.
Received files are available in Files → On My iPhone → Omasend → Received.
The iPhone interface uses safe areas, touch sized controls, bottom sheet menus,
a photo-first source chooser, multi-select system photo/video and file pickers,
and the system share sheet. Transfers run while the app is open.

For a public, unsigned IPA that users can sign with their own Apple account:

```sh
python3 scripts/ios.py
```

This writes `dist/omasend-VERSION-aarch64-apple-ios-unsigned.ipa`. It contains no
personal provisioning profile and requires signing before installation.

Android ARM64 and x86_64 builds require JDK 17, Android SDK platform 35, build tools 36,
NDK 27.2.12479018, and the `aarch64-linux-android` and `x86_64-linux-android` Rust targets:

```sh
export ANDROID_HOME=/path/to/Android/sdk
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.2.12479018"
export NSH_KEYSTORE_PASSWORD=YOUR_KEYSTORE_PASSWORD
python3 scripts/android.py --keystore /path/to/release.p12 --alias omasend
```

The signed APK is written to `dist/`. Android uses system photo/video and document
pickers, app-private received files, clipboard access, and read-only URI sharing.
Release builds use the same persistent keystore for updates. GitHub Actions reads
`ANDROID_KEYSTORE_BASE64` and `ANDROID_KEYSTORE_PASSWORD` from repository secrets.

Build the standalone release executable with:

```sh
cargo build --manifest-path ext/omasend/Cargo.toml --release --locked
```

The releases also include `omasend-tui` archives for macOS, Linux, and Windows.
Extract the archive and run `./omasend-tui` (`omasend-tui.exe` on Windows).
Build the standalone terminal version with:

```sh
cargo build --manifest-path ext/omasend/Cargo.toml --release --locked --no-default-features --features tui --bin omasend-tui
```

The terminal build uses NSH's Rust terminal backend and does not require GTK or
a graphical session. File dialogs and system clipboard access use the host's
available desktop services.

Linux desktop builds require a C/C++ compiler, pkg-config, GTK 4.14 or later, GStreamer 1.x
with its base plugin libraries, OpenSSL, and XCB development files. The native file picker uses xdg-desktop-portal.
Install `wl-clipboard` for clipboard support on Wayland.

## License

MIT licensed. An independent community project.

## More projects

- [Disktree](https://huacnlee.github.io/disktree/) — A native disk-space explorer for macOS and Linux. See what fills your disk as a nested treemap, and review every path before removing anything.
- [Omamail](https://huacnlee.github.io/omamail/) — A native email and calendar app with multiple accounts and keyboard navigation. Runs as an Omarchy plugin or a standalone desktop app.
- [Noop](https://huacnlee.github.io/noop/) — Your own AI team. Claude Code and Codex agents on your own computers do the daily work and only ask when something really needs you.
- [huacnlee/cargo](https://huacnlee.github.io/cargo/) — A drop-in Cargo fork: every git worktree of a project shares one build directory, which stays under a size limit on its own.
- [omarchy-mihoro](https://github.com/huacnlee/omarchy-mihoro) — An Omarchy bar panel for Mihoro. Monitor your proxy, switch between Rule, Global, and Direct modes, and manage subscriptions.
- [omarchy-which-key](https://github.com/huacnlee/omarchy-which-key) — Which Key for the desktop. Hold Super to see a shortcut guide drawn from your active Omarchy and Hyprland keybindings.
