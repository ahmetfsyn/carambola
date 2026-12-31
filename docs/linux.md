# Carambola on Linux

This document describes the Linux x86_64 implementation, supported environments,
packaging, verification status, and known limitations.

## Support target

- **Architecture:** Linux x86_64. ARM64 is not built or packaged yet.
- **Distributions:** Ubuntu 22.04 LTS and newer, Debian 12 and newer.
- **Desktops:** GNOME, KDE Plasma, and XFCE.
- **Display servers:** X11 and Wayland.
- **Packages:** Debian package (`.deb`) and AppImage.

Do not assume that a distribution, desktop, or display server outside this list
is supported. The application uses XDG Desktop Portal APIs on Wayland, so
feature availability also depends on the portal backend shipped by the
distribution and desktop environment.

## Verification status

The Linux implementation is covered by automated builds, unit tests, and
headless integration tests in GitHub Actions on Ubuntu 22.04. The headless
tests use Xvfb and a private D-Bus session. They exercise:

- application startup and window creation;
- opening the Settings and About windows;
- direct X11 screen capture;
- opening the fullscreen selection overlay;
- X11 global shortcut registration and activation through XTEST;
- closing the overlay with Escape;
- clean shutdown;
- Debian package installation, execution, and removal;
- AppImage extraction, execution, and the same headless smoke test;
- Debian 12 package dependency resolution and `carambola --version`.

Headless Xvfb tests do not validate a real compositor, XDG Desktop Portal
responses, StatusNotifierItem tray integration, clipboard interoperability across
applications, notification daemons, fractional scaling, or multi-monitor hot-plug
behavior. Those checks require real desktop sessions.

### Manual verification required

No real desktop session was available while preparing this Linux port. The
following matrix must be completed before claiming production readiness for a
specific desktop:

| Environment | Version | Status |
| --- | --- | --- |
| Ubuntu GNOME, Wayland | 22.04+ | Not manually tested yet |
| Ubuntu GNOME, X11 | 22.04+ | Not manually tested yet |
| Debian 12 KDE Plasma, Wayland | 12 | Not manually tested yet |
| Debian 12 XFCE, X11 | 12 | Not manually tested yet |

Use the checklist in [Manual desktop test checklist](#manual-desktop-test-checklist)
for each environment.

## Feature matrix

| Feature | X11 | Wayland | Notes |
| --- | --- | --- | --- |
| Screenshot capture | Direct X11 capture | XDG Desktop Portal `Screenshot` | Wayland capture requires portal authorization |
| Global shortcut | `XGrabKey` on the root window | XDG Desktop Portal `GlobalShortcuts` | Wayland needs a portal backend that implements `GlobalShortcuts` |
| System tray | StatusNotifierItem over D-Bus | StatusNotifierItem over D-Bus | Needs a StatusNotifierItem watcher; fallback control window otherwise |
| Clipboard image and text | `arboard` X11 backend | `arboard` Wayland data-control or XWayland fallback | Pure Wayland without data-control or XWayland cannot copy |
| Annotation editor | Yes | Yes | Same Slint overlay and tools on both display servers |
| PNG export | Yes | Yes | Uses GTK file picker through `zenity` or `kdialog` |
| Save folder picker | Yes | Yes | `zenity`, falling back to `kdialog` |
| OCR | Optional Tesseract CLI | Optional Tesseract CLI | English model only (`-l eng`) |
| Notifications | D-Bus `org.freedesktop.Notifications` | D-Bus `org.freedesktop.Notifications` | Requires a notification daemon |
| Settings | XDG config directory | XDG config directory | Atomic JSON persistence |
| Updates | Manual | Manual | Linux update checks are intentionally hidden |

## Runtime dependencies

Required libraries on Ubuntu 22.04+ and Debian 12+:

```bash
sudo apt install \
  libc6 libfontconfig1 libfreetype6 \
  libx11-6 libx11-xcb1 libxcb1 libxcursor1 libxi6 libxrandr2 \
  libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri libegl-mesa0
```

Recommended packages for full functionality:

```bash
sudo apt install xdg-desktop-portal zenity tesseract-ocr tesseract-ocr-eng
```

Notes:

- On Wayland, install the portal backend for your desktop as well, for example
  `xdg-desktop-portal-gnome`, `xdg-desktop-portal-kde`, or
  `xdg-desktop-portal-gtk` (XFCE uses a suitable backend from its distribution).
- `tesseract-ocr` and `tesseract-ocr-eng` are optional. Without Tesseract, OCR
  reports an actionable error and asks you to install Tesseract and the English
  language file.
- `zenity` or `kdialog` is needed for the save folder picker and Save As dialog.
  Without either, those dialogs report that a dialog tool must be installed.
- `libgl1-mesa-dri` and `libegl-mesa0` provide Mesa software rendering for
  systems without hardware OpenGL. On Ubuntu and Debian desktops these are
  normally already installed.
- Notifications use the session D-Bus `org.freedesktop.Notifications` service.
  No `libnotify` library is required.

### Build dependencies

```bash
sudo apt install \
  build-essential pkg-config \
  libfontconfig1-dev libfreetype6-dev \
  libx11-dev libx11-xcb-dev libxcb1-dev libxcb-render0-dev \
  libxcb-shape0-dev libxcb-xfixes0-dev \
  libxcursor-dev libxi-dev libxrandr-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev \
  libegl1-mesa-dev libgl1-mesa-dev libdbus-1-dev
```

For the automated tests and package validation also install:

```bash
sudo apt install xvfb xauth dbus-x11 xdotool desktop-file-utils dpkg-dev fakeroot file binutils libfuse2
```

## Build from source

Install Rust stable with `rustfmt` and `clippy` (`rustup` is recommended), then
run from the `native-app` directory:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets
cargo test --locked
cargo build --locked --release
```

Run the optimized binary directly:

```bash
./target/release/carambola --version
./target/release/carambola
```

The binary starts a StatusNotifierItem tray icon when a watcher is available. If
no tray watcher is running, a control window opens with New Screenshot,
Settings, About, and Quit actions.

## Packaging

### Debian package

Build the package from the repository's `native-app` directory after building
the release binary:

```bash
./packaging/linux/build-deb.sh
```

The script writes `dist/carambola_<version>_amd64.deb` at the repository root.
Install it with:

```bash
sudo apt install ./dist/carambola_1.3.0_amd64.deb
```

Or, after copying the package to a machine:

```bash
sudo apt install ./carambola_1.3.0_amd64.deb
```

Remove or purge it with:

```bash
sudo apt remove carambola
sudo apt purge carambola
```

The package installs:

- `/usr/bin/carambola`
- `/usr/share/applications/io.carambola.Carambola.desktop`
- `/usr/share/metainfo/io.carambola.Carambola.metainfo.xml`
- `/usr/share/icons/hicolor/{16x16,24x24,32x32,48x48,64x64,256x256}/apps/io.carambola.Carambola.png`
- `/usr/share/doc/carambola/copyright`

Removing the package does not delete user settings under
`$XDG_CONFIG_HOME/Carambola/settings.json` (or `~/.config/Carambola/settings.json`).

### AppImage

Build the AppImage after building the release binary:

```bash
./packaging/linux/build-appimage.sh
```

The first run downloads `appimagetool` from its official GitHub release into the
user cache. The script writes `dist/Carambola-<version>-x86_64.AppImage` at the
repository root.

Run the AppImage from a downloaded file:

```bash
chmod +x Carambola-1.3.0-x86_64.AppImage
./Carambola-1.3.0-x86_64.AppImage
```

The AppImage bundles fontconfig (including its configuration files), FreeType,
X11/XCB, Wayland, and xkbcommon libraries. It intentionally does not bundle
graphics drivers (`libGL`, `libEGL`, `libdrm`), fonts, or base system libraries
such as glibc. Install the Mesa/OpenGL runtime dependencies and a desktop font
package on the host. If FUSE is unavailable, run:

```bash
./Carambola-1.3.0-x86_64.AppImage --appimage-extract-and-run
```

Desktop integration (menu entry, icon, file association) is provided by the
AppImage's embedded desktop entry and icon, but installing it into an
application menu requires an AppImage integration tool from your desktop or
distribution. Carambola does not bundle an integration daemon.

There is no Linux automatic updater. Download a newer `.deb` or AppImage
manually from the GitHub Releases page and replace the old package or file.
Linux update controls are hidden in Settings.

## Platform implementation

The platform layer is split under `native-app/src/platform/`:

- `linux/mod.rs`: session detection, single-instance lock, tray watcher
  detection, clipboard worker, notifications, shutdown cleanup.
- `linux/x11.rs`: RandR monitor enumeration, DPI resolution, X11 capture,
  keysym lookup, modifier conversion, and key grabs.
- `linux/wayland.rs`: XDG Desktop Portal `Screenshot` requests, file URI
  handling, and shortcut trigger formatting.
- `linux/hotkey.rs`: X11 `XGrabKey` service and Wayland `GlobalShortcuts` portal
  service.
- `mod.rs`: shared platform interface used by the rest of the application.
- Windows-specific code remains under `windows.rs`, `tray.rs`,
  `windows_startup.rs`, `windows_updater.rs`, and related Windows-only modules.

### X11 capture

`linux/x11.rs` enumerates monitors with RandR (`GetMonitors`), falls back to the
root screen geometry when RandR reports no monitors, and reads `Xft.dpi` when
available. If `Xft.dpi` is absent, DPI is derived from RandR physical dimensions
with a safe fallback to 96 DPI. Capture selects the monitor under the pointer,
reads the root window with `GetImage`, and converts 16/24/32-bit ZPixmap data to
opaque RGBA using the visual masks and image byte order. The selected monitor is
re-verified before the overlay opens. X11 capture does not use shell commands.

### Wayland capture

Wayland sessions use `org.freedesktop.portal.Screenshot` through
`org.freedesktop.portal.Desktop`. The request is sent with `interactive=true`, so
the compositor can show its own permission/selection UI and the user can cancel.
The returned `file://` URI is validated, percent-decoded, read, decoded to RGBA,
and the portal screenshot file is removed after it has been loaded into memory.
Errors for missing portals, cancellation, permission refusal, invalid URIs, and
decode failures are returned to the overlay status line; Carambola does not fall
back to direct X11 capture on Wayland.

Wayland capture does not use PipeWire because the `Screenshot` portal returns a
PNG file rather than a stream. ScreenCast/PipeWire capture would be needed for a
continuous or monitor-preconfigured capture session and is not implemented.

### Global shortcuts

On X11, `linux/hotkey.rs` registers the shortcut with `XGrabKey` on the root
window using the keysym for the configured key and lock/Mod2 modifier variants.
Registration failure is reported to the control window and Settings; changing
the shortcut in Settings unbinds only after the new shortcut registers
successfully, then restores the previous shortcut if persistence fails.

On Wayland, the shortcut service creates an XDG `GlobalShortcuts` session,
binds a `capture` shortcut with the configured trigger as
`preferred_trigger`, listens for `Activated` signals, closes the portal session
on shutdown, and surfaces portal/bind errors. The `GlobalShortcuts` portal is
not implemented by every desktop release. When it is unavailable, the app does
not fall back to XGrabKey on Wayland; it reports the limitation and keeps the
tray/control-window actions available.

### System tray and lifecycle

The Linux tray uses Slint's `SystemTrayIcon` (`ksni`, a native
StatusNotifierItem D-Bus implementation). Carambola checks for
`org.kde.StatusNotifierWatcher` or `org.freedesktop.StatusNotifierWatcher`
before creating the tray icon. If neither watcher is present, or the tray icon
cannot be created, a control window is shown with New Screenshot, Settings,
About, and Quit actions. On GNOME, install the AppIndicator and
KStatusNotifierItem Support extension to get a system tray; KDE Plasma provides
StatusNotifierItem natively; XFCE needs a status-notifier plugin. Closing the
control window quits the application when no tray is available; closing the
overlay or Settings/About hides only that window.

Single-instance behavior uses an advisory file lock at
`$XDG_RUNTIME_DIR/carambola-instance.lock`, with cache-directory and temporary
directory fallbacks. A second launch exits without creating a second tray icon.

### Clipboard

Clipboard access runs on a dedicated worker thread that keeps the
`arboard::Clipboard` instance alive for the application lifetime so X11
selection ownership is retained after copying. On Wayland, `arboard` tries the
`wlr-data-control` protocol first and falls back to the X11 clipboard through
XWayland when data-control is unavailable (for example on GNOME with XWayland).
On a pure Wayland session without data-control or XWayland, copying returns an
actionable error instead of panicking. Both RGBA image and UTF-8 text copies are
supported. The worker shuts down with the event loop.

### Settings and directories

- Settings file: `$XDG_CONFIG_HOME/Carambola/settings.json`, falling back to
  `~/.config/Carambola/settings.json`.
- Default save folder: `XDG_PICTURES_DIR` from
  `$XDG_CONFIG_HOME/user-dirs.dirs`, falling back to `~/Pictures`.
- No Windows paths or registry keys are used on Linux.
- The Windows startup toggle and Windows update controls are hidden because
  `startup-supported` and `updater-supported` remain false on Linux.

### OCR

Linux OCR runs the local `tesseract` executable with the captured crop sent via
stdin (`--oem 1 --psm 6 -l eng`). Install `tesseract-ocr` and
`tesseract-ocr-eng` (or the equivalent package names on your distribution). If
Tesseract is missing, OCR reports: `Install Tesseract OCR and the eng.traineddata
language file to use offline text recognition`. Only English (`eng`) is
requested by the current command line.

### Notifications

Notifications run on a dedicated background worker and call
`org.freedesktop.Notifications.Notify` on the session D-Bus with app name
`Carambola`, desktop entry `io.carambola.Carambola`, and a 5 second expiration.
The worker uses a 3 second D-Bus method timeout and logs failures, so an
unavailable or slow notification service does not block capture or export. No
shell command and no `libnotify` dependency is used.

## Manual desktop test checklist

Run these checks on each matrix environment using the built `.deb` or AppImage.
Record the distribution version, desktop version, display server, session type
(`echo $XDG_SESSION_TYPE`), and portal backend package version.

1. **Install and launch:** install the package, run `carambola --version`, launch
   from the application menu. Verify the window title is Carambola and the icon
   matches `io.carambola.Carambola`.
2. **Tray:** verify the tray icon appears (or the control window fallback opens
   on GNOME without the AppIndicator extension). Verify New Screenshot,
   Settings, About, and Quit work from the tray/control window.
3. **Capture:** press the configured shortcut, verify compositor permission
   prompts on Wayland, and verify the overlay shows the captured monitor image.
   Cancel with Escape; confirm the app remains running.
4. **Multi-monitor and scaling:** repeat capture on every monitor and with
   different scale factors. Verify the overlay covers the selected monitor and
   pointer coordinates align in the annotation editor.
5. **Annotation tools:** draw with pen, arrow, rectangle, triangle, ellipse,
   text, and mosaic; use undo/redo; select and move/resize annotations; copy the
   result and save it as PNG; reopen the saved PNG and compare.
6. **Clipboard:** copy an image and paste it into another application (image
   editor and chat application); copy OCR text and paste it into a text editor.
7. **OCR:** with `tesseract-ocr` and `tesseract-ocr-eng` installed, select text
   in a screenshot and run OCR; verify the recognized text is copied and a
   notification appears. Test with Tesseract removed to confirm the actionable
   error message.
8. **Notifications:** trigger a copy/save/OCR action and verify a native
   notification appears; disable notifications in Settings and verify none
   appears.
9. **Settings:** change the save folder, capture shortcut, and notification
   preference; restart the app and verify settings persisted. Verify the
   shortcut change reports conflicts and that startup/update controls are not
   shown.
10. **Lifecycle:** verify second launch does not create a second instance;
    verify closing windows and Quit clean up the tray icon and leave no
    `carambola` process running; verify no screenshot/portal temporary file is
    left behind after cancel/export.

Headless reproduction steps for CI/local automation:

```bash
# From repository root, after building the release binary
bash native-app/packaging/linux/smoke-test.sh native-app/target/release/carambola
bash native-app/packaging/linux/test-x11-shortcut.sh native-app/target/release/carambola
```

## Troubleshooting

- **No graphical session detected:** launch Carambola inside an X11 or Wayland
  desktop session. `WAYLAND_DISPLAY` selects the Wayland/portal backend;
  `DISPLAY` selects X11 when no Wayland display is set.
- **Wayland portal unavailable:** install `xdg-desktop-portal` and the backend
  package for your desktop (`xdg-desktop-portal-gnome`, `xdg-desktop-portal-kde`,
  or `xdg-desktop-portal-gtk`). Check with
  `systemctl --user status xdg-desktop-portal`.
- **Global shortcut unavailable on Wayland:** check whether your portal backend
  implements `org.freedesktop.portal.GlobalShortcuts`. If it does not, use the
  tray/control window to capture or log in to an X11 session. Do not expect
  `XGrabKey` to work on Wayland.
- **No tray icon:** on GNOME install the AppIndicator and KStatusNotifierItem
  Support extension; on XFCE install a StatusNotifierItem plugin. The control
  window opens when no tray watcher is available.
- **Blank or blank-transparent windows:** verify Mesa GL drivers
  (`libgl1-mesa-dri`, `libegl-mesa0`) are installed. You can force the Slint
  software renderer with `SLINT_BACKEND=winit-software carambola`.
- **Clipboard copy fails on Wayland:** install/enable XWayland or use a
  compositor supporting the wlr data-control protocol; pure Wayland sessions
  without either cannot receive clipboard writes from Carambola.
- **OCR fails:** install `tesseract-ocr` and `tesseract-ocr-eng`; verify with
  `tesseract --version`.
- **Folder dialogs do not open:** install `zenity` (GNOME/Ubuntu) or `kdialog`
  (KDE).
- **Collect logs:** run with `RUST_LOG=debug carambola` from a terminal. Logs do
  not include image pixel data or recognized text unless OCR explicitly reports
  the completion message; avoid sharing full logs if they contain local paths.

## Security notes

- Carambola never requires root privileges and does not elevate privileges on
  Linux.
- External commands are started with argument arrays (`zenity`, `kdialog`,
  `tesseract`); no shell command strings are constructed.
- Wayland capture and global shortcuts go through the XDG Desktop Portal and
  respect the compositor's permission and cancellation responses. Carambola does
  not bypass portals with direct X11 capture on Wayland.
- Portal-provided `file://` URIs are restricted to local paths before reading;
  remote-host URIs are rejected. The portal screenshot file is removed after
  it is loaded into memory.
- Settings are stored in the user's XDG config directory; captures stay on the
  machine unless the user copies or saves them.
- Temporary clipboard work happens in memory and on the clipboard; no shell
  temporary files are used by the application for clipboard writes.
