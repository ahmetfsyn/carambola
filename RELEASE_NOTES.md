# Carambola 1.3

Carambola 1.3 is a production release of the unified Rust and Slint desktop
application for Windows 10/11 x64.

## What's new

- Improved annotation interaction: middle-mouse selection panning, `Ctrl+Left`
  annotation dragging, live transparent movement, and a compact text editor
  with Windows GDI text measurement for multiline and Turkish text.
- Fixed and expanded `Ctrl+Z` / `Ctrl+Y` undo and redo across annotation
  additions, moves, edits, and deletions, including toolbar history controls.
- Restored Copy and Save desktop notifications with corrected notification
  identity, cleaner preview cleanup, and privacy-safe diagnostics.
- Fixed a startup background transition in the About Carambola and Settings
  windows by revealing opaque windows only after their first rendered frame.
- Added the About Carambola dialog with the official `AboutSlint` widget.
- Added the PolyForm Noncommercial License 1.0.0, `LICENSE`,
  `THIRD-PARTY-NOTICES`, contribution terms, and Slint Royalty-Free 2.0
  attribution in the application and on the website.
- Updated the installer and portable archive to include `LICENSE` and
  `THIRD-PARTY-NOTICES`.

## Included

- Monitor-under-pointer capture with a movable and resizable selection,
  including middle-mouse selection panning.
- Pen, arrow, rectangle, triangle, ellipse, text, and mosaic annotations, with
  `Ctrl+Left` annotation moving, compact text editing, and `Ctrl+Z` / `Ctrl+Y`
  undo and redo for annotation edits.
- Clipboard copy, PNG save, background Windows OCR, tray controls, About
  Carambola with Slint Royalty-Free 2.0 attribution, and a configurable global
  capture shortcut.
- Per-user `Carambola-Setup-1.3.exe` installer with Apps & Features
  registration, Start Menu shortcuts, an optional desktop shortcut, `LICENSE`,
  and `THIRD-PARTY-NOTICES`.
- Standalone `Carambola.exe` and `Carambola-1.3-Windows-x64.zip` containing
  `Carambola.exe`, `README.txt`, `LICENSE`, and `THIRD-PARTY-NOTICES`.
- Installed copies can check for compatible stable updates from Settings.
  Downloads use HTTPS, verify the published SHA-256 checksum, and require
  confirmation before opening the normal per-user installer. Debug and portable
  builds hide the update control because they cannot use the installer handoff.
- Upgrades and uninstall retain settings and diagnostics under
  `%APPDATA%\Carambola`; close the app before upgrading or uninstalling.
- Windows file and product metadata use the name Carambola and public version
  `1.3`.

## Requirements and limitations

- Windows 10/11 x64. OCR requires a suitable installed Windows OCR language.
- The installer and portable EXE/ZIP are not Authenticode-signed.
- Updates are manual and available only in installed copies. Portable copies
  must be updated by replacing their files with the new portable download.
- macOS and Linux are not supported release targets.
- Carambola is source-available under the PolyForm Noncommercial License 1.0.0.
  See `LICENSE` and `THIRD-PARTY-NOTICES` in the release archive.
- Automated checks cover build, packaging, installer registration, update
  gating, and window rendering; some interactive Windows behaviors still require
  manual verification.
