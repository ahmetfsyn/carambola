# Carambola 1.2

Carambola 1.2 is a production release of the unified Rust and Slint desktop
application for Windows 10/11 x64.

## What's new

- The text annotation editor now keeps a visible input area, so new and existing
  text annotations accept keyboard input when the editor opens.
- Installed copies can check for compatible stable updates from Settings.
  Downloads use HTTPS, verify the published SHA-256 checksum, and require
  confirmation before opening the normal per-user installer.

## Included

- Monitor-under-pointer capture with a movable and resizable selection,
  including middle-mouse selection panning.
- Pen, arrow, rectangle, triangle, ellipse, text, and mosaic annotations, with
  `Ctrl+Left` annotation moving, compact text editing, and `Ctrl+Z` / `Ctrl+Y`
  undo and redo for annotation edits.
- Clipboard copy, PNG save, background Windows OCR, tray controls, About
  dialog with Slint Royalty-Free 2.0 attribution, and a configurable global
  capture shortcut.
- Per-user `Carambola-Setup-1.2.exe` installer with Apps & Features
  registration, Start Menu shortcuts, an optional desktop shortcut, `LICENSE`,
  and `THIRD-PARTY-NOTICES`.
- Standalone `Carambola.exe` and `Carambola-1.2-Windows-x64.zip` containing
  `Carambola.exe`, `README.txt`, `LICENSE`, and `THIRD-PARTY-NOTICES`.
- Upgrades and uninstall retain settings and diagnostics under
  `%APPDATA%\Carambola`; close the app before upgrading or uninstalling.
- Windows file and product metadata use the name Carambola and public version
  `1.2`.
- PolyForm Noncommercial License 1.0.0, third-party notices, and Slint
  Royalty-Free 2.0 attribution.

## Requirements and limitations

- Windows 10/11 x64. OCR requires a suitable installed Windows OCR language.
- The installer and portable EXE/ZIP are not Authenticode-signed.
- Updates are manual and available only in installed copies. Portable copies
  must be updated by replacing their files with the new portable download.
- macOS and Linux are not supported release targets.
- Carambola is source-available under the PolyForm Noncommercial License 1.0.0.
  See `LICENSE` and `THIRD-PARTY-NOTICES` in the release archive.
- Interactive physical Windows regression checks have not been completed.
