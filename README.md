# Carambola

Carambola is a lightweight screenshot tool for Windows and Linux. Capture a
monitor, select a region, annotate it, then copy the result or save it as a PNG.
The current desktop application is written in Rust and Slint and runs from the
notification area or system tray.

## Download and run

Download the latest **Windows x64** release from
[GitHub Releases](https://github.com/ahmetfsyn/carambola/releases/latest). Releases
provide `Carambola-Setup-1.3.exe`, a portable ZIP, a standalone executable,
`SHA256SUMS.txt`, and the project `LICENSE` and `THIRD-PARTY-NOTICES`.

Linux x86_64 packages (`.deb` and AppImage) are built by the Linux CI workflow
and attached as workflow artifacts; they are not part of the Windows release
assets yet. See [docs/linux.md](docs/linux.md) for Linux installation,
dependencies, compatibility, limitations, and manual verification steps.

The per-user installer places Carambola under
`%LOCALAPPDATA%\Programs\Carambola`, adds a Start Menu shortcut, and offers an
optional desktop shortcut. Close Carambola before upgrading or uninstalling;
the installer will not terminate it automatically. Settings and diagnostics
under `%APPDATA%\Carambola` are retained by upgrades and uninstall.

For the portable ZIP, extract it to a folder you control and run
`Carambola.exe`. Keep the folder in a stable location: Windows toast
registration uses the executable's current path. The standalone download
contains the same application. The standalone executable and installer are not
Authenticode-signed, so Windows may show a publisher warning.

Supported release targets are Windows 10 or 11 x64, and Linux x86_64 on Ubuntu
22.04 LTS or newer and Debian 12 or newer with GNOME, KDE Plasma, or XFCE on
X11 or Wayland. macOS remains unsupported. Linux support depends on XDG Desktop
Portal backends and desktop tray support; see [docs/linux.md](docs/linux.md) for
the feature matrix and known limitations. The app does not require WebView2.

## Features

- Start a capture with the global shortcut or the notification-area menu.
- Capture the monitor under the pointer and select, move, or resize a crop.
- Annotate with a pen, arrow, rectangle, triangle, ellipse, text, and mosaic
  redaction; choose colors and stroke widths, and undo or redo edits.
- Copy the rendered crop as an image or save it as a PNG.
- Run OCR on a background worker using Windows' installed OCR language packs,
  or the optional Tesseract executable on Linux.
- Configure the capture shortcut, save folder, and notification preference in
  Settings.
- Manually check for updates from Settings in an installed Windows copy of
  Carambola.
- Show optional native notifications after successful image export and OCR.

## Use Carambola

1. Launch Carambola. It starts in the notification area without a main window.
   On Linux, it uses a StatusNotifierItem tray when a watcher is available; if
   no tray watcher exists, a control window opens instead.
2. Press **Ctrl+Shift+S** or choose **New Screenshot** from the tray menu.
3. Drag to select an area. Use the floating tools to annotate or redact it.
   On Wayland, the compositor's XDG Desktop Portal screenshot dialog may ask for
   permission or target selection before the annotation overlay opens.
4. Choose **Copy** or **Save**, or press **Escape** to cancel.

While the capture overlay is open, **Ctrl+C** copies the image, **Ctrl+S** saves
it to the configured folder, and **Ctrl+Shift+S** opens Save As. Text editing
keeps keyboard focus on the editor.

### OCR behavior

OCR runs in the background; it does not show a centered busy popup. A nonempty
recognized result is copied to the clipboard. Empty results and errors leave
the existing clipboard contents unchanged. Every OCR outcome closes the
overlay, then reports the result through a native notification when
notifications are enabled.

Install the desired language pack through Windows language settings if OCR
cannot find a suitable language. Recognition uses Windows.Media.Ocr and does
not bundle a model.

On Linux, OCR runs the optional `tesseract` CLI on a background worker and
currently requests the English model (`-l eng`). Install `tesseract-ocr` and
`tesseract-ocr-eng`; without them OCR reports an actionable error. Linux
notifications use the desktop D-Bus notification service.

### Settings and files

On Windows, settings are stored at `%APPDATA%\Carambola\settings.json` (with a
per-user Roaming-folder fallback if `APPDATA` is unavailable). On Linux, they
are stored at `$XDG_CONFIG_HOME/Carambola/settings.json`, falling back to
`~/.config/Carambola/settings.json`. The default save folder is the user's
Pictures directory (on Linux, `XDG_PICTURES_DIR` from `user-dirs.dirs` when
present, otherwise `~/Pictures`). Save As writes to the path you select. Windows
startup and update controls are hidden in Linux builds; Linux updates are
manual.

Captures and OCR are processed locally. Carambola does not upload images or
recognized text. Copy places data on the shared system clipboard. On Linux,
Wayland capture and global shortcuts go through the XDG Desktop Portal and
respect compositor permission and cancellation responses; portal screenshot
files are removed after being loaded into memory. Enabled Windows notification
previews are temporary local PNG files retained while Windows may display the
toast; toast setup also creates a per-user Start Menu shortcut. Optional window
diagnostics can record window titles, paths, bounds, and native handles when
explicitly enabled with a diagnostics build or environment variable. Do not
enable them when those local details should not be logged.

## Build and validate

Use Windows with a stable Rust MSVC toolchain and the Windows SDK. From
`native-app` run:

```powershell
cargo fmt --all -- --check
cargo clippy --locked --all-targets
cargo test --locked --all-targets
cargo check --locked
cargo build --locked --release
.\tools\Test-ReleaseMetadata.ps1
```

On Linux, install the build dependencies listed in
[docs/linux.md](docs/linux.md), then run the same commands from `native-app`
with `cargo`:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets
cargo test --locked --all-targets
cargo build --locked --release
packaging/linux/build-deb.sh
packaging/linux/build-appimage.sh
```

Linux headless checks run under Xvfb with `dbus-run-session`:

```bash
bash packaging/linux/smoke-test.sh target/release/carambola
bash packaging/linux/test-x11-shortcut.sh target/release/carambola
```

Cargo builds `target\release\carambola.exe` on Windows; distribution packages
present it as `Carambola.exe`. Cargo stores a three-component technical version such as
`1.3.0` because its package metadata and Windows numeric version resource need
that form. The public Carambola version is the first two components (`1.3`),
and the matching release tag is `v1.3`. The patch component must stay zero;
increment the public minor version for each new release. Cargo downloads are
needed the first time; add `--offline` after dependencies are present locally.

The release workflow runs the same checks, builds into a fresh runner directory,
and validates the two-part public tag against the Cargo package version before
it creates a release. It uses a pinned Inno Setup command-line compiler to add
the per-user installer alongside the standalone EXE, portable ZIP, and SHA-256
checksums. To build the installer locally, run this from the repository root:

```powershell
.\scripts\build-windows-installer.ps1
```

The script builds the Windows release executable when needed. Install Inno
Setup 7 from its official download page if `ISCC.exe` is not found; the script
does not download or run third-party installers.

An installed copy can check GitHub Releases from **Settings → Check updates**.
The updater considers only newer stable two-part versions with the current
Windows x64 EXE, portable ZIP, installer, and checksum manifest; legacy tag
formats and incomplete or prerelease releases are skipped. It downloads over
HTTPS, verifies the installer SHA-256 against `SHA256SUMS.txt`, and asks before
downloading. A small handoff waits for Carambola to exit before opening the
normal per-user Setup program, which retains `%APPDATA%\Carambola`. Updates are
manual and never install silently. Debug builds and portable copies hide the
update control because the updater can only replace an installed copy; replace
portable files using the portable release download.

The native app implementation is under `native-app/src`, and the Slint overlay
is in `native-app/ui/overlay.slint`. See
[native-app/WINDOWS_MANUAL_REGRESSION.md](native-app/WINDOWS_MANUAL_REGRESSION.md)
for hardware-dependent checks. Automated tests do not replace physical Windows
verification.

## Technology

- Rust, Cargo, and Slint for the application and interface.
- Winit for the Windows and Linux event loop and window integration.
- Windows APIs for display capture, clipboard access, dialogs, OCR, notifications,
  tray operations, and global shortcuts.
- Linux X11 (`x11rb`), XDG Desktop Portal (`zbus`), `arboard`, Tesseract, and
  Slint's StatusNotifierItem tray for Linux display capture, clipboard, portals,
  OCR, notifications, and tray integration.
- GitHub Actions for Windows and Linux checks, release packaging, and checksums.
- Cloudflare Workers for the independently deployed marketing website.

## Contributing

Keep changes scoped to the native application or its independent marketing
website. Before a pull request, run formatting, Clippy, and all native Rust
tests. Include the Windows version, display scaling, monitor arrangement, and
reproduction steps for Windows-specific issues. Keep screenshots, OCR output,
and diagnostic logs out of commits unless they are intentionally reviewed test
fixtures.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the contribution terms, including the
license grant required for contributions to be redistributed under the project
license and to preserve the maintainer's ability to offer separate commercial
licenses.

## Limitations

Windows x64 and Linux x86_64 (Ubuntu 22.04+ and Debian 12+) are the supported
release targets. ARM64, macOS, and other Linux distributions are not supported.
Windows builds have no Authenticode code signature. Windows display layouts, OCR
language availability, and notification behavior depend on the Windows
environment. Some display and tray lifecycle cases still require manual
verification.

Linux-specific limitations:

- Wayland capture and global shortcuts depend on XDG Desktop Portal backends
  and compositor permission prompts. `GlobalShortcuts` is not available on
  every desktop release; without it, use the tray/control window or an X11
  session.
- Wayland capture uses the interactive `Screenshot` portal; the compositor
  chooses the captured target and multi-monitor overlay placement may be
  restricted by the compositor. PipeWire/ScreenCast capture is not implemented.
- GNOME requires the AppIndicator and KStatusNotifierItem Support extension for
  a tray icon; otherwise Carambola opens its control window.
- GNOME Wayland clipboard support requires XWayland (or a compositor providing
  wlr data-control); pure Wayland sessions without either cannot copy.
- Linux OCR requires the optional Tesseract CLI and currently uses only the
  English model.
- There is no Linux automatic updater; update packages manually.
- Real GNOME, KDE Plasma, and XFCE desktop sessions still require the manual
  verification described in [docs/linux.md](docs/linux.md).

## License

Copyright (c) 2026 Ahmet Sayan.

Carambola is source-available software distributed under the
[PolyForm Noncommercial License 1.0.0](LICENSE). Personal, educational, research
and other permitted noncommercial uses are allowed under the license. Commercial
use requires separate written permission from the copyright holder.

Carambola is not OSI-approved open-source software. Separate commercial licensing
may be available from the copyright holder. Compiling and distributing Carambola
does not change the license of third-party components.

Third-party components and their required license texts are listed in
[THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES). The Slint UI toolkit is used under the
Slint Royalty-Free License 2.0; the application shows the Slint attribution in
its About screen and the website shows the Slint attribution badge.
