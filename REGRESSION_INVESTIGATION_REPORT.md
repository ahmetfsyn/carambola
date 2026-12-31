# Carambola – Regression Investigation Report

**Audit Date:** 2026-12-30  
**Mode:** Read-Only Root-Cause Investigation (no source code, build output, or Git state modified)  
**Target Workspace:** `E:\Projects\carambola`  
**Reference Worktree:** `E:\Projects\carambola-integration`  

---

## Executive Summary

All three reported regressions observed in the current debug build (`E:\Projects\carambola\native-app\target\debug\carambola-native.exe`, compiled `2026-12-30 22:52:36`) share a **single primary root cause**: the debug build was compiled from `E:\Projects\carambola` on branch `feat/annotation-ux-mouse-interactions`, which is based on commit **`cfd8a4c`** (`dev`, v1.1.1, `2026-11-09`) — **12 commits behind `master` (`89b7722`, tag `v1.2`, `2026-11-11`)** and separate from the later `2026-12-27` integration work in `E:\Projects\carambola-integration`.

Because `feat/annotation-ux-mouse-interactions` was branched from `dev` (`cfd8a4c`) and never rebased onto or merged with `master` (`89b7722`), the current working tree contains the staged annotation UX/mouse-interaction work (including working middle-mouse selection panning) and a licensing/About pass, while **omitting all production features and bug fixes that landed on `master` in `cb31505` (v1.0), `cc995ff`, `dfd52e3` (v1.2.0), and `89b7722` (v1.2)** — as well as the Windows notification worker refactor performed in `E:\Projects\carambola-integration`.

### Summary of Findings

| Reported Issue | Status in Current `E:\Projects\carambola` Build | Primary Root Cause | Important Secondary Factor |
|---|---|---|---|
| **A. Manual Update Check Missing** | **Confirmed Broken** | Entire native updater subsystem (`core/updater.rs`, `platform/windows_updater.rs`, Settings UI button & callback) was introduced on `master` in `cc995ff` and does not exist on `cfd8a4c` / `feat/annotation-ux-mouse-interactions`. | Even on `master` (`89b7722`) and `carambola-integration`, the `"Check updates"` button is intentionally hidden (`visible: root.updater-supported`) whenever `windows_updater::is_installed_copy()` returns `false` (checks for `unins000.exe` next to the executable — always `false` in `target\debug\` builds). |
| **B. Undo / Redo (`Ctrl+Z` / `Ctrl+Y`) Not Working** | **Confirmed Broken** | `AnnotationDocument` history, `AnnotationEditor::undo()/redo()`, and toolbar Undo/Redo buttons are intact, **but** keyboard shortcut routing in `overlay.slint`, `core/lifecycle.rs`, and `main.rs` only handles `Ctrl+C`, `Ctrl+S`, and `Ctrl+Shift+S`. `Ctrl+Z` / `Ctrl+Y` routing was added on `master` in `cb31505` and is absent on `cfd8a4c`. | None in core history recording; toolbar button clicks still execute undo/redo. |
| **C. Desktop Notifications Missing (Copy & Save)** | **Confirmed Broken (Code-Level)** | Copy and Save still trigger `platform::show_screenshot_notification()`, **but** `E:\Projects\carambola` uses the old `91632be` implementation of `windows_notifications.rs`, which has 4 concrete defects (advisory `Setting()` hard-failing on `ERROR_NOT_FOUND`, wrong AUMID/shortcut without startup registration, per-call `RoInitialize`/`RoUninitialize` tearing down the WinRT MTA while pending toasts are alive, and `IShellLinkW` called on MTA instead of STA). These were fixed across `cb31505` (`master`) and `E:\Projects\carambola-integration`. | Runtime verification of OS notification settings / Focus Assist and `%APPDATA%\Carambola\settings.json` (`notifications_enabled`) could not be read from inside the workspace sandbox and should be confirmed manually after applying fixes. |

---

## Repository State

### Main Repository (`E:\Projects\carambola`)

| Property | Value |
|---|---|
| Repository root | `E:/Projects/carambola` |
| Current branch | `feat/annotation-ux-mouse-interactions` (local only, no upstream) |
| `HEAD` commit | `cfd8a4c681686c96471d4cc5416e3153949745f8` (`fix(ci): guard native release jobs to version tags`, `2026-11-09`) |
| Relation to `dev` / `origin/dev` | Identical (`cfd8a4c`, 0 ahead / 0 behind) |
| Relation to `master` / `origin/master` / tag `v1.2` | `89b7722424b13aa30f5e4d740eccc774512ab3da` (**0 ahead / 12 behind**) |
| Staged changes (`git diff --cached`) | **34 files changed** (`+13,713 / -824` lines) |
| Unstaged changes (`git diff`) | **None** |
| Untracked files | **None** |
| Package metadata (`native-app/Cargo.toml`) | `name = "carambola-native"`, `version = "1.1.1"`, `license = "PolyForm-Noncommercial-1.0.0"` |
| Latest built debug binary | `E:\Projects\carambola\native-app\target\debug\carambola-native.exe` (`35,251,200` bytes, `2026-12-30 22:52:36`) |
| Existing release binaries | `carambola-native.exe` (`2026-12-30 13:00:12`), older `carambola.exe` (`2026-11-11 10:41:02`) |

#### Staged Changes in `E:\Projects\carambola`
The 34 staged entries fall into two groups:
1. **Annotation UX & mouse interactions:** `native-app/src/core/interaction.rs` (new, 681 lines), `native-app/src/core/annotations.rs`, `native-app/src/core/annotation_render.rs`, `native-app/src/core/mod.rs`, `native-app/src/core/workflow_test.rs`, `native-app/src/main.rs`, `native-app/ui/overlay.slint`, and `native-app/ui/icons/{check,move,x}.svg`.
2. **Licensing / About / repository documentation:** `LICENSE` (PolyForm Noncommercial 1.0.0), `LICENSES/Slint-Royalty-Free-2.0.md`, `THIRD-PARTY-NOTICES`, `LICENSING_COMPLIANCE_REPORT.md`, `PROJECT_AUDIT_REPORT.md`, `PROJECT_STATUS.md`, `CONTRIBUTING.md`, `native-app/Cargo.toml`, `native-app/about.{hbs,toml}`, `native-app/src/core/lifecycle.rs` (`TrayCommand::About` / `AppAction::OpenAbout`), `native-app/src/platform/tray.rs` (`About Carambola` menu item), `TODO.md` (emptied), `.github/workflows/deploy-website.yml` (deleted), `.github/workflows/release-native.yml`, and website Slint attribution assets.

### Integration Worktree (`E:\Projects\carambola-integration`)

| Property | Value |
|---|---|
| Worktree metadata (`E:\Projects\carambola\.git\worktrees\carambola-integration`) | `gitdir`: `E:/Projects/carambola-integration/.git`, `HEAD`: `89b7722424b13aa30f5e4d740eccc774512ab3da` (detached at `master` / `v1.2`) |
| Key source files present (modified `2026-12-27`) | `core/updater.rs`, `platform/windows_updater.rs`, `platform/windows_startup.rs`, `core/interaction.rs`, `core/lifecycle.rs` (with `Undo`/`Redo`), `core/notification_preview.rs` (with `sweep_stale_preview_files()`), `platform/windows_notifications.rs` (refactored MTA worker + STA shortcut helper + `shutdown_notification_worker()`), `ui/overlay.slint` (with `Ctrl+Z`/`Ctrl+Y`, startup toggle, `"Check updates"` button, and `AboutSlint` under MIT license), `src/main.rs` |
| Debug executable in `carambola-integration\native-app\target\debug\` | None found |

### Relevant Branches & Tags
- `master`, `origin/master`, tag `v1.2`: `89b7722` (`fix(ui): restore text annotation typing`)
- `dev`, `origin/dev`, `feat/annotation-ux-mouse-interactions`, `fix/adobe-overlay-flash`: `cfd8a4c` (`fix(ci): guard native release jobs to version tags`)
- `codex/carambola-v1.0-production-release`, tag `v1.0`: `cb31505` (`release: prepare Carambola v1.0 production`)
- `feat/auto-update-and-windows-notifications`: `b63b784` (legacy Tauri React/TS updater & notifications)
- `feat/native-annotation-completion`: `38ce655` (initial native `AnnotationDocument` undo/redo + toolbar buttons)
- `chore/preserve-dev-work-2026-11-08`: `91632be` (initial native `windows_notifications.rs` + `OverlayShortcut` for Copy/Save)

### Investigation Limitations
- No interactive GUI run was executed (per strict read-only policy).
- OS user profile paths (`%APPDATA%\Carambola\settings.json`, `%LOCALAPPDATA%\Carambola\logs\notifications.log`, and Start Menu `.lnk` entries) and `E:\Projects\carambola-integration\.git` were inaccessible to sandboxed shell commands; source files in `E:\Projects\carambola-integration` were read directly for comparison.

---

## Regression 1: Manual Update Check

### Last Known Working Implementation

There were two distinct historical implementations of manual update checking in Carambola:

1. **Legacy Tauri UI (`b63b784`, `2026-11-03`):**
   - `src/components/settings/ShortcutModal.tsx` and `src/lib/updater.ts` implemented a `"Check for Updates"` button inside the Tauri settings modal.
   - **Intentionally removed in `e2d220e` (`2026-11-09`, `feat(native): prepare v1.1.1 release`)** when the entire Tauri frontend/backend (`src/`, `src-tauri/`) was retired in favor of `native-app/`.

2. **Native Rust / Slint Implementation (`cc995ff`, `2026-11-11`, `feat: prepare Carambola production release` — present on `master` / `v1.2` `89b7722` and `E:\Projects\carambola-integration`):**
   - **Core updater logic:** `native-app/src/core/updater.rs` (339 lines) — parses GitHub releases JSON, validates semver compatibility (`compatible_update`), verifies published `SHA256SUMS.txt` checksums via Windows BCrypt (`expected_installer_checksum`, `verify_installer`).
   - **Windows platform updater:** `native-app/src/platform/windows_updater.rs` (437 lines) — checks installed status via `is_installed_copy()`, queries GitHub Releases API over WinHTTP HTTPS (`check_for_updates`), prompts user via `MessageBoxW` (`confirm_update`), downloads and verifies installer (`download_and_verify`), and hands off to Inno Setup (`start_handoff`, `run_handoff_if_requested`).
   - **Settings UI (`native-app/ui/overlay.slint` on `89b7722`):**
     - `SettingsPrototype` defines `in property <bool> updater-supported: false;`, `in-out property <bool> update-checking: false;`, and `callback check-for-updates();`.
     - Renders label `"Windows app updates"` and button `"Check updates"` / `"Checking…"`, gated by `visible: root.updater-supported;`.
   - **Controller wiring (`native-app/src/main.rs` on `89b7722`):**
     - `settings_window.set_updater_supported(platform::windows_updater::is_installed_copy());`
     - `settings_window.on_check_for_updates(...)` spawns a background thread calling `platform::windows_updater::check_for_updates(env!("CARGO_PKG_VERSION"))` and updates `settings-message` / triggers download & handoff.

### Current Implementation (`E:\Projects\carambola`)

- **`native-app/ui/overlay.slint` (lines 937–1081):** `SettingsPrototype` has height `324px` and contains only:
  - `Default save folder` (`choose-save-directory`)
  - `Global capture shortcut` (`shortcut-key-captured`)
  - `Screenshot notifications` (`notifications-toggled`)
  - `Close` (`close-settings`)
  - No `updater-supported`, no `update-checking`, no `check-for-updates` callback, no `"Check updates"` button (nor the `startup-supported` / `"Start Carambola when Windows starts"` toggle from `cb31505`).
- **`native-app/src/core/mod.rs` & `native-app/src/platform/mod.rs`:** Neither `core::updater` nor `platform::windows_updater` exists on this branch.
- **`native-app/Cargo.toml`:** Missing `semver = "1.0.28"`, `Win32_Security_Cryptography`, and `Win32_Networking_WinHttp` (all added in `cc995ff` on `master`).

### Critical Secondary Finding: Debug-Build Visibility Gate on `master` / `v1.2`

Even after restoring `cc995ff` / `89b7722` (or running from `E:\Projects\carambola-integration`), inspect `windows_updater::is_installed_copy()` (`89b7722:native-app/src/platform/windows_updater.rs`):

```rust
pub fn is_installed_copy() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|path| {
            path.parent()
                .map(|directory| directory.join("unins000.exe"))
        })
        .is_some_and(|uninstaller| uninstaller.is_file())
}
```

And in `89b7722:native-app/ui/overlay.slint` (and `E:\Projects\carambola-integration\native-app\ui\overlay.slint`, lines 1134–1162):

```slint
Text {
    ...
    visible: root.updater-supported;
    text: "Windows app updates";
}
Rectangle {
    ...
    visible: root.updater-supported;
    ...
    Text { text: root.update-checking ? "Checking…" : "Check updates"; }
}
```

Because `target\debug\carambola.exe` (or `carambola-native.exe`) does not sit alongside an Inno Setup `unins000.exe`, `is_installed_copy()` **intentionally returns `false` in portable and `cargo run`/debug builds**, hiding the button completely in Settings even on `v1.2`.

### Required Analysis Answers (Regression 1)
1. **Was the functionality deleted?** The Tauri updater was intentionally deleted in `e2d220e`; the native updater (`cc995ff`) was **never merged into `dev` / `feat/annotation-ux-mouse-interactions`**, so it is completely absent from the current branch.
2. **Was only the UI removed?** No — on the current branch (`cfd8a4c`), **both** the UI and the entire native updater backend (`core/updater.rs`, `platform/windows_updater.rs`, `main.rs` handler) are absent.
3. **Was the event handler disconnected?** Not disconnected — never present on `cfd8a4c`.
4. **Lifecycle/threading cause?** No.
5. **Was a working code path replaced?** Yes, by developing and building on `feat/annotation-ux-mouse-interactions` (base `cfd8a4c`) instead of `master` (`89b7722`).
6. **Intentional or accidental?** **Accidental branch-base regression** (missing `cc995ff` from `master`). Note, however, that hiding the button on non-installed/debug binaries in `cc995ff` *was* intentional design (`is_installed_copy()`).
7. **Exact commits:** Introduced on `master` in **`cc995ff`** (`2026-11-11`); absent on current branch base **`cfd8a4c`** (`2026-11-09`).
8. **Smallest correction:** Rebase/integrate `feat/annotation-ux-mouse-interactions` onto `master` (`89b7722`) (or cherry-pick/merge `cb31505`..`89b7722`). If the button should also be visible (or shown disabled with an explanatory message) in debug/portable builds, adjust `overlay.slint` visibility / `is_installed_copy()` behavior deliberately.

### Root Cause & Confidence
- **Root Cause:** Building from `cfd8a4c`-based `feat/annotation-ux-mouse-interactions` which lacks commit `cc995ff` (native updater + Settings UI). Secondary note: `cc995ff` itself hides the button in debug/portable builds lacking `unins000.exe`.
- **Confidence:** **High (100% confirmed by code and Git history).**

---

## Regression 2: Undo / Redo (`Ctrl+Z` / `Ctrl+Y`)

### Complete Execution Path Trace (Keyboard Input → History Mutation)

#### Current Behavior in `E:\Projects\carambola` (Broken for Keyboard, Working for Toolbar Buttons)

1. **OS / Winit window event (`native-app/src/main.rs`, lines 2152–2181):**
   - `overlay.window().on_winit_window_event` handles `WindowEvent::Focused(false)`, `WindowEvent::ModifiersChanged` (updates `control-held` and hover cursor when `!text-entry-visible`), and `WindowEvent::ScaleFactorChanged`.
   - All `KeyboardInput` events hit `_ => return EventResult::Propagate;` and pass cleanly into Slint. **No winit handler intercepts `Ctrl+Z` or `Ctrl+Y`.**
2. **Focus handling (`native-app/ui/overlay.slint` & `native-app/src/main.rs`):**
   - `OverlayPrototype` has two `FocusScope`s:
     - `escape-scope` (`overlay.slint`, lines 891–934): focused on `changed visible`, `changed text-entry-visible => false`, and via `overlay.invoke_focus_selection()` (`main.rs` lines 1145, 1517, 2911, 3154, 3178, 3204, 3244, 3283, 3308, 3488, 3525).
     - `text-editor-scope` (`overlay.slint`, lines 660–684): wraps `text-input := TextEdit`, focused only when `text-entry-visible` is `true`.
   - Toolbar `ToolbarIconButton`s (`overlay.slint`, lines 124–150) use `TouchArea` without `FocusScope` and do not steal focus from `escape-scope`.
3. **Slint keyboard shortcut filter (`native-app/ui/overlay.slint`, lines 894–926) — BREAKPOINT #1:**
   ```slint
   } else if (root.annotation-mode && root.selection-width > 0px && root.selection-height > 0px
       && event.modifiers.control
       && (event.text == "c" || event.text == "C" || event.text == "s" || event.text == "S")) {
       root.overlay-shortcut-requested(
           event.text,
           event.modifiers.control,
           event.modifiers.shift,
           root.text-entry-visible
       );
       accept
   }
   ```
   - When the user presses `Ctrl+Z` or `Ctrl+Y`, `event.text` is `"z"`/`"Z"` or `"y"`/`"Y"`. It **fails the `if` condition** on line 909, falls through to `else { reject }`, and **`overlay-shortcut-requested` is never invoked**.
4. **Rust shortcut resolver (`native-app/src/core/lifecycle.rs`, lines 35–58) — BREAKPOINT #2:**
   ```rust
   pub enum OverlayShortcut {
       Copy,
       SaveDefault,
       SaveAs,
   }

   pub fn overlay_shortcut(
       key: &str,
       control: bool,
       shift: bool,
       text_editor_active: bool,
   ) -> Option<OverlayShortcut> {
       if !control || text_editor_active {
           return None;
       }
       match (key.to_ascii_lowercase().as_str(), shift) {
           ("s", true) => Some(OverlayShortcut::SaveAs),
           ("s", false) => Some(OverlayShortcut::SaveDefault),
           ("c", false) => Some(OverlayShortcut::Copy),
           _ => None,
       }
   }
   ```
   - `OverlayShortcut` has **no `Undo` or `Redo` variants**, and `overlay_shortcut()` returns `None` for `"z"` and `"y"`.
5. **Rust callback dispatcher (`native-app/src/main.rs`, lines 3805–3815) — BREAKPOINT #3:**
   ```rust
   overlay.on_overlay_shortcut_requested(move |key, control, shift, text_editor_active| {
       let Some(overlay) = weak_overlay.upgrade() else {
           return;
       };
       match overlay_shortcut(key.as_str(), control, shift, text_editor_active) {
           Some(OverlayShortcut::Copy) => overlay.invoke_copy_image(),
           Some(OverlayShortcut::SaveDefault) => overlay.invoke_save_default_png(),
           Some(OverlayShortcut::SaveAs) => overlay.invoke_save_png(),
           None => {}
       }
   });
   ```
   - No dispatch to `overlay.invoke_undo_annotation()` or `overlay.invoke_redo_annotation()`.
6. **Underlying Undo/Redo Implementation (INTACT & CONNECTED TO TOOLBAR ONLY):**
   - **Annotation creation & history recording:**
     - Drawing tools: `handle_canvas_pointer_up` (`main.rs`, lines 2050–2079) calls `editor.finish(style, crop.width(), crop.height())` → `AnnotationEditor::finish()` (`annotations.rs`, lines 1558–1572) → `AnnotationDocument::add()` (`annotations.rs`, lines 768–795), which truncates redo tail, inserts the annotation, pushes `AnnotationAction::Added(annotation)` to `self.history`, and increments `self.cursor`.
     - Text commit: `commit_text_draft()` (`main.rs` line 3466 → `annotations.rs` lines 1447–1477) calls `edit_text()` or `add_styled_text()`, pushing `Modified` or `Added` to `self.history`.
     - Annotation move (`Ctrl+Left` drag): `finish_annotation_move_at()` (`main.rs` line 2137 → `annotations.rs` lines 1402–1414) calls `document.update_geometry()`, pushing `Modified` to `self.history`.
     - Preview & UI flags: `refresh_annotation_preview()` (`main.rs`, lines 2345–2356) reads `editor.can_undo()` / `editor.can_redo()` and updates `overlay.set_can_undo(can_undo)` and `overlay.set_can_redo(can_redo)`.
   - **Undo/Redo callbacks (`main.rs`, lines 3531–3559):**
     - `overlay.on_undo_annotation` locks `state.editor`, calls `editor.undo()` (`annotations.rs`, lines 1484–1489 → `AnnotationDocument::undo()`, lines 926–958), and refreshes the rendered preview.
     - `overlay.on_redo_annotation` calls `editor.redo()` (`annotations.rs`, lines 1491–1496 → `AnnotationDocument::redo()`, lines 960–995) and refreshes the preview.
   - **Toolbar UI buttons (`overlay.slint`, lines 499–512):**
     - Undo and Redo `ToolbarIconButton`s remain wired to `root.undo-annotation()` and `root.redo-annotation()`.
   - **Middle-mouse panning (`interaction.rs` & `main.rs`):** Does not conflict with or interfere with keyboard events or undo/redo history (correctly moves only selection geometry).

### Last Known Working Behavior (`cb31505` / `89b7722` on `master` & `E:\Projects\carambola-integration`)

Commit **`cb31505`** (`2026-11-10`, `release: prepare Carambola v1.0 production`) added full `Ctrl+Z` / `Ctrl+Y` keyboard shortcut support:
- **`native-app/src/core/lifecycle.rs`:** Added `OverlayShortcut::Undo` (`("z", false)`) and `OverlayShortcut::Redo` (`("y", false)`) plus unit test `overlay_undo_redo_shortcuts_route_only_when_text_entry_is_inactive`.
- **`native-app/ui/overlay.slint`:** Updated `escape-scope` `key-pressed` to accept `Ctrl+Z` / `Ctrl+Y` (when `!event.modifiers.shift` and `!text-input.has-focus`), allowing `TextEdit` to keep native undo/redo while focused, and passing `text-input.has-focus` to `overlay-shortcut-requested`. Also added `changed text-entry-awaiting-position` focus handoff so `escape-scope` regains focus while repositioning text.
- **`native-app/src/main.rs`:** Added `Some(OverlayShortcut::Undo) => overlay.invoke_undo_annotation()` and `Some(OverlayShortcut::Redo) => overlay.invoke_redo_annotation()`.

All three of these changes are also present in `E:\Projects\carambola-integration` (`overlay.slint` lines 906–951, `lifecycle.rs` lines 33–62, `main.rs` lines 4043–4055).

### Required Analysis Answers (Regression 2)
1. **Was the functionality deleted?** No — `AnnotationDocument`/`AnnotationEditor` undo/redo and toolbar buttons remain intact.
2. **Was only the UI removed?** No — toolbar buttons are still present; **keyboard shortcut wiring** is missing.
3. **Was the event handler disconnected?** **Yes** — at all 3 layers of the keyboard shortcut pipeline (`overlay.slint` `escape-scope`, `lifecycle.rs` `overlay_shortcut`, and `main.rs` `on_overlay_shortcut_requested`) because those additions from `cb31505` do not exist on `cfd8a4c`.
4. **Lifecycle/threading cause?** No.
5. **Was a working code path replaced?** No — `feat/annotation-ux-mouse-interactions` is branched from `cfd8a4c` (before `cb31505`).
6. **Intentional or accidental?** **Accidental branch-base regression.**
7. **Exact commits:** Undo/redo history + toolbar buttons added in **`38ce655`** (`2026-11-05`); `Ctrl+C`/`Ctrl+S` shortcuts added in **`91632be`** (`2026-11-08`); `Ctrl+Z`/`Ctrl+Y` keyboard shortcuts added on `master` in **`cb31505`** (`2026-11-10`); current branch base **`cfd8a4c`** (`2026-11-09`) predates `cb31505`.
8. **Smallest correction:** Port the `cb31505` `OverlayShortcut::Undo`/`Redo` changes to `native-app/src/core/lifecycle.rs`, `native-app/ui/overlay.slint` (`escape-scope` + `changed text-entry-awaiting-position`), and `native-app/src/main.rs` (`on_overlay_shortcut_requested`), or rebase onto `89b7722`.

### Root Cause & Confidence
- **Root Cause:** Missing `cb31505` keyboard shortcut wiring for `Ctrl+Z` / `Ctrl+Y` across `overlay.slint:907-918`, `lifecycle.rs:35-58`, and `main.rs:3805-3815` due to building from `cfd8a4c`-based branch.
- **Confidence:** **High (100% confirmed by code and Git history).**

---

## Regression 3: Desktop Notifications (Copy & Save)

### Complete Execution Path Trace

#### 1. Copy Operation Path (`E:\Projects\carambola`)
1. `overlay.on_copy_image` (`native-app/src/main.rs`, lines 3732–3802):
   - Reads `notifications_enabled` from `application_settings` (line 3739–3742) and `owner_hwnd` from `clipboard_owner_hwnd` (tray HWND, line 3738).
   - Calls `start_export_operation(..., ExportKind::Copy, ...)`:
     - Spawns worker thread → `annotation_render::render_composite(&crop, &annotations)` → `platform::copy_image_to_clipboard(&rendered, owner_hwnd)` (`platform/windows.rs`, lines 489–540).
     - Returns `Ok(ExportSuccess { message: "Image copied to clipboard", preview: rendered })`.
   - On UI thread via `slint::invoke_from_event_loop` (`main.rs`, lines 442–469):
     - Computes `export_notification(&result, ExportKind::Copy)` → `Some("Screenshot copied")` (`lifecycle.rs`, lines 60–65).
     - Invokes `on_success` → `close_capture_after_export` (`main.rs`, lines 91–101) → `schedule_capture_close` (`main.rs`, lines 103–187) with `PendingScreenshotNotification { message: "Screenshot copied", preview, owner_hwnd, enabled: notifications_enabled }`.
   - (Note: on copy *failure*, `report_copy_failure` at `main.rs:72-78` calls `platform::show_notification` → `tray::show_notification` using Win32 `Shell_NotifyIconW(NIM_MODIFY, NIF_INFO)`.)

#### 2. Save Operation Path (`E:\Projects\carambola`)
1. `overlay.on_save_png` (Save As, `main.rs:3698-3713`) and `overlay.on_save_default_png` (Quick Save, `main.rs:3715-3730`) both call `request_save()` (`main.rs`, lines 245–379):
   - Reads `save_directory` and `notifications_enabled` from `application_settings` (lines 272–280).
   - Spawns worker thread → `render_composite` → `core::export::write_png(&path, &rendered)`.
   - On UI thread via `slint::invoke_from_event_loop`:
     - Computes `export_notification(&result, ExportKind::Save)` → `Some("Screenshot saved")`.
     - Invokes `close_capture_after_export` → `schedule_capture_close` with `PendingScreenshotNotification { message: "Screenshot saved", preview, owner_hwnd, enabled: notifications_enabled }`.

#### 3. Fade-Out & Notification Dispatch (`main.rs`, lines 127–185)
- `schedule_capture_close` starts a `160ms` `slint::Timer::single_shot` to fade out and hide the overlay (`overlay.hide()`, `set_fullscreen(false)`).
- After fade-out completes, if `notification.enabled` is `true`, it schedules a `100ms` `slint::Timer::single_shot` (`main.rs`, lines 170–184):
  ```rust
  slint::Timer::single_shot(std::time::Duration::from_millis(100), move || {
      thread::spawn(move || {
          if let Err(error) = platform::show_screenshot_notification(
              &notification.message,
              notification.owner_hwnd,
              &notification.preview,
          ) {
              log::warn!("Could not show export success notification: {error}");
          }
      });
  });
  ```
- **Confirmed:** Both Copy and Save operations **still invoke** `platform::show_screenshot_notification()` → `windows_notifications::show_screenshot_notification()`. The tray thread (`platform/tray.rs`) is healthy and unrelated to success toasts (it stays alive until `TrayService::drop` after `slint::run_event_loop_until_quit()` returns at `main.rs:3997`).

#### 4. Windows Notification Implementation Defects in `E:\Projects\carambola`

Inspecting `E:\Projects\carambola\native-app\src\platform\windows_notifications.rs` (lines 1–314, unchanged since `91632be` on `2026-11-08`) and comparing against `cb31505` (`master` / v1.0–v1.2) and `E:\Projects\carambola-integration` reveals **four distinct defects**:

1. **Hard failure on `notifier.Setting()` error (`windows_notifications.rs`, lines 117–124) — CRITICAL:**
   ```rust
   let setting = notifier
       .Setting()
       .map_err(|error| format!("Could not read the Windows notification setting: {error}"))?;
   super::trace_event(&format!("toast.notification_setting value={setting:?}"));
   if setting != NotificationSetting::Enabled {
       return Err(format!("Windows notifications are disabled ({setting:?})"));
   }
   ```
   - As explicitly documented in `cb31505`'s fix (`check_notification_setting` + unit test `unreadable_setting_does_not_prevent_windows_show_from_running`):
     > *"Setting() is advisory. On some unpackaged installations it returns `ERROR_NOT_FOUND` (`0x80070490`) despite a valid notifier. Let `Show()` report the actual submission result instead of suppressing every toast."*
   - In `E:\Projects\carambola`, any `Err` from `notifier.Setting()` immediately aborts before `notifier.Show(&toast)` is ever called, logging only a `log::warn!` (invisible in non-console GUI runs unless `RUST_LOG` is attached).

2. **Wrong `APP_USER_MODEL_ID`, wrong Start Menu shortcut name, and NO startup registration (`windows_notifications.rs`, lines 36, 179–245; `main.rs`, lines 2380–2425):**
   - `E:\Projects\carambola` registers `APP_USER_MODEL_ID = "Carambola.Native.Screenshot"` and creates `"%APPDATA%\Microsoft\Windows\Start Menu\Programs\Carambola Screenshot Notifications.lnk"` **lazily inside `show_screenshot_notification_inner()`** on the first export rather than at startup.
   - `main.rs` on `cfd8a4c` never calls `initialize_notification_registration()` at startup (added in `cb31505` at `main.rs:1584`).
   - Windows Shell/Explorer indexes Start Menu shortcut AUMIDs asynchronously; creating or mutating a `.lnk` milliseconds before calling `CreateToastNotifierWithId` / `Show` causes Windows to fail to resolve the AUMID or silently drop the toast. Furthermore, `cb31505` switched `APP_USER_MODEL_ID` back to `"io.carambola.desktop"` and `"Carambola.lnk"` (removing the old `"Carambola Screenshot Notifications.lnk"`) to match the existing Windows registration and Inno Setup installer.

3. **Short-lived per-toast COM/WinRT apartment teardown (`windows_notifications.rs`, lines 54–66, 87–168):**
   - Every export spawns a fresh anonymous `thread::spawn` (`main.rs:174`), calls `RoInitialize(RO_INIT_MULTITHREADED)` via `let _com = ComApartment::initialize()?`, attaches `Activated`/`Dismissed`/`Failed` WinRT `TypedEventHandler` callbacks, stores `_toast` and `_preview` in global `PENDING_NOTIFICATIONS`, calls `notifier.Show(&toast)`, and **immediately returns**, dropping `_com` (`RoUninitialize()`) and terminating the thread while WinRT proxies and event registrations are still live.
   - `E:\Projects\carambola-integration\native-app\src\platform\windows_notifications.rs` explicitly identified and fixed this exact lifecycle bug with a dedicated long-lived MTA worker thread (`carambola-notifications`, `NotificationWorker`), keeping the MTA alive for the entire process lifetime and tearing it down cleanly via `platform::shutdown_notification_worker()` on exit.

4. **Shell COM (`IShellLinkW` / `IPersistFile`) executed on an MTA thread with manual `%APPDATA%` path join (`windows_notifications.rs`, lines 183–245):**
   - `ensure_start_menu_shortcut()` instantiates `CoCreateInstance(&ShellLink, ...)` directly inside the `RO_INIT_MULTITHREADED` (MTA) thread instead of an STA apartment (`CoInitializeEx(None, COINIT_APARTMENTTHREADED)`), and constructs the Start Menu path from `APPDATA` rather than `SHGetKnownFolderPath(&FOLDERID_Programs, ...)`.
   - `E:\Projects\carambola-integration\native-app\src\platform\windows_notifications.rs` (lines 423–508) moved shortcut creation onto a dedicated STA thread (`carambola-toast-shortcut`) using `StaCom` + `SHGetKnownFolderPath(&FOLDERID_Programs)`.

5. **Pre-existing bug confirmation in Git history (`cfd8a4c:TODO.md`):**
   - Commit `cfd8a4c` (the exact base of the current branch) contained `TODO.md` explicitly recording this unresolved defect on `dev`:
     > `- Notification banner reported as not appearing. Original note: “notification banner gorunmuyor. son chat gpt konusmasına bak promtu ver.”`
   - The staged changes on `feat/annotation-ux-mouse-interactions` emptied `TODO.md` without pulling in the `cb31505` or `carambola-integration` notification fixes.

### Required Analysis Answers (Regression 3)
1. **Was the functionality deleted?** No — Copy and Save still invoke `show_screenshot_notification()`.
2. **Was only the UI removed?** No — Settings still has the `"Screenshot notifications"` On/Off toggle (`overlay.slint:1032-1051`).
3. **Was the event handler disconnected?** No — export success still chains into `schedule_capture_close` → `show_screenshot_notification`.
4. **Was a lifecycle or threading change responsible?** **Yes (by omission of fixes)** — the current branch retains the broken per-toast `RoInitialize`/`RoUninitialize` thread model, MTA `ShellLink` creation, lazy shortcut registration, and hard-failing `notifier.Setting()` check from `91632be`, lacking both the `cb31505` fixes and the `carambola-integration` long-lived MTA worker + STA shortcut helper.
5. **Was a previously working code path replaced?** Yes — running from `cfd8a4c` regressed from `cb31505`/`89b7722`/`carambola-integration` back to the broken `91632be` notification code.
6. **Intentional or accidental?** **Accidental branch-base regression.**
7. **Exact commits:** Broken initial native toast implementation added in **`91632be`** (`2026-11-08`, present unchanged at **`cfd8a4c`**); AUMID/shortcut/startup/`Setting()`/`notifications.log` fixes landed on `master` in **`cb31505`** (`2026-11-10`); MTA `NotificationWorker` + STA shortcut + stale preview sweep added in **`E:\Projects\carambola-integration`** (`2026-12-27`).
8. **Smallest correction:** Adopt `E:\Projects\carambola-integration`'s `windows_notifications.rs`, `notification_preview.rs`, `platform/mod.rs` exports, and `main.rs` startup (`initialize_notification_registration()`) + shutdown (`shutdown_notification_worker()`) hooks.

### Manual Runtime Verification Steps (Non-Destructive)
Because `%APPDATA%` / `%LOCALAPPDATA%` and OS toast banners could not be observed from the read-only sandbox:
1. Run the current debug binary from a terminal with logging enabled:
   ```powershell
   $env:RUST_LOG = "info"
   E:\Projects\carambola\native-app\target\debug\carambola-native.exe
   ```
   Perform one Copy and one Save and check stderr for:
   - `Could not show export success notification: Could not read the Windows notification setting: ...` (confirms Defect #1: `Setting()` hard failure)
   - `Windows toast failed after Show id=... hresult=...` (confirms async toast failure / AUMID / COM teardown)
   - Absence of any toast log line (indicates `notifications_enabled: false` in `%APPDATA%\Carambola\settings.json`).
2. Check `%APPDATA%\Carambola\settings.json` to confirm `"notifications_enabled": true`.
3. Check Windows Settings → System → Notifications (ensure global Notifications and `Carambola` are enabled, and Do Not Disturb / Focus Assist is off).
4. Once `cb31505` / `carambola-integration` notification code is restored, run `--test-notification` and inspect `%LOCALAPPDATA%\Carambola\logs\notifications.log` for `stage=toast_submission result=accepted_by_windows` and `stage=notification_history result=entry_found`.

### Root Cause & Confidence
- **Root Cause:** Branch `feat/annotation-ux-mouse-interactions` (`cfd8a4c`) runs the defective `91632be` `windows_notifications.rs` lacking the `cb31505` (`master`) and `carambola-integration` fixes (`Setting()` error handling, `io.carambola.desktop` + `Carambola.lnk` startup registration, long-lived MTA worker, and STA shortcut creation).
- **Confidence:** **High for code-level root cause** (4 confirmed defects present in `E:\Projects\carambola` and explicitly fixed in `cb31505` and `carambola-integration`); **runtime log check recommended** to confirm which of the 4 defects fires first on this specific Windows profile and rule out local OS/DND suppression.

---

## Regression Timeline

| Commit | Date | Changed Subsystem | Previous Behavior | New Behavior | Regression Risk |
|---|---|---|---|---|---|
| `b63b784` | 2026-11-03 | Tauri Settings UI, Updater, Notifications (`src/`, `src-tauri/`) | No in-app updater UI | Added `"Check for Updates"` button in Tauri `ShortcutModal.tsx` and updater/notification diagnostics | Baseline (Tauri era) |
| `38ce655` | 2026-11-05 | Native Annotations (`annotations.rs`, `main.rs`, `overlay.slint`) | No native undo/redo | Added `AnnotationDocument` undo/redo history and Undo/Redo toolbar buttons (no keyboard shortcuts yet) | Low |
| `91632be` | 2026-11-08 | Native Notifications & Shortcuts (`windows_notifications.rs`, `lifecycle.rs`, `overlay.slint`, `main.rs`) | Tray balloon notifications only; no `Ctrl` overlay shortcuts | Added `OverlayShortcut` (`Copy`/`SaveDefault`/`SaveAs` only — no `Undo`/`Redo`) and initial WinRT `windows_notifications.rs` (AUMID `Carambola.Native.Screenshot`, lazy MTA shortcut, hard-failing `Setting()`, per-call `RoInitialize`/`RoUninitialize`) | **High** (notifications broken — tracked in `TODO.md`; `Ctrl+Z`/`Y` not yet wired) |
| `e2d220e` | 2026-11-09 | Tauri Removal / Native v1.1.1 (`dev`) | Legacy Tauri app with updater existed alongside `native-app/` | Deleted `src/` and `src-tauri/` (including Tauri updater UI); `native-app` had no updater yet | Medium (native parity gap until `cc995ff`) |
| `cfd8a4c` *(Current `HEAD` of `E:\Projects\carambola`)* | 2026-11-09 | CI (`release-native.yml`) on `dev` | Native v1.1.1 (`e2d220e`) | Release tag guard only. **No updater, no `Ctrl+Z`/`Y`, broken `91632be` notifications.** | **Critical (stale base for `feat/annotation-ux-mouse-interactions`)** |
| `3bffd92` | 2026-11-09 | Merge `dev` (`cfd8a4c`) into `master` | `master` at v1.1.0 | Brought `cfd8a4c` into `master` | Low |
| `cb31505` *(tag `v1.0`)* | 2026-11-10 | `lifecycle.rs`, `overlay.slint`, `main.rs`, `windows_notifications.rs`, `windows_startup.rs` on `master` | No `Ctrl+Z`/`Y`; broken notifications; no startup toggle; binary `carambola-native` | **Added `Ctrl+Z`/`Ctrl+Y` shortcuts**; **fixed notifications** (`io.carambola.desktop`, `Carambola.lnk`, startup registration, advisory `Setting()`, `notifications.log`); added startup toggle; renamed crate/bin to `carambola` | **Fix commit (missing from `E:\Projects\carambola`)** |
| `cc995ff` | 2026-11-11 | `core/updater.rs`, `platform/windows_updater.rs`, `overlay.slint`, `main.rs` on `master` | No native manual update check | **Added native manual `"Check updates"` button** in Settings (visible when `is_installed_copy()` / `unins000.exe` exists) + GitHub release & SHA-256 verifier + text-editor focus timer | **Fix/feature commit (missing from `E:\Projects\carambola`)** |
| `89b7722` *(tag `v1.2`, `master`)* | 2026-11-11 | `overlay.slint`, `main.rs`, `Cargo.toml` on `master` | Text editor inner viewport collapsed | Restored visible `TextEdit` input height + regression test | **Fix commit (missing from `E:\Projects\carambola`)** |
| Uncommitted (`E:\Projects\carambola-integration`) | 2026-12-27 | `windows_notifications.rs`, `notification_preview.rs`, `interaction.rs`, `overlay.slint`, `main.rs`, MIT licensing | `89b7722` (`v1.2`) | Integrated annotation UX/mouse interactions onto `89b7722` AND refactored `windows_notifications.rs` to long-lived MTA `NotificationWorker` + STA shortcut thread + `shutdown_notification_worker()` + stale preview sweep | **Integrated fix state (not reflected in `E:\Projects\carambola`)** |
| Staged (`E:\Projects\carambola`, `feat/annotation-ux-mouse-interactions`) | 2026-12-27 / built 2026-12-30 | `interaction.rs`, `annotations.rs`, `main.rs`, `overlay.slint`, PolyForm Noncommercial licensing | `cfd8a4c` (`dev`) | Added middle-mouse panning, annotation move/hit-testing, compact text editor, `AboutPrototype`, and PolyForm licensing **on top of stale `cfd8a4c`** — missing `cb31505`, `cc995ff`, `89b7722`, and `carambola-integration` notification fixes | **Confirmed source of all 3 reported regressions** |

---

## Recommended Fix Plan

### Architectural Recommendation (Preferred — Resolves All 3 Issues Cleanly)
Reconcile the repository branch split rather than patching `cfd8a4c` piecemeal:
- **Rebase or merge `feat/annotation-ux-mouse-interactions` onto `master` (`89b7722`)**, and reconcile it with the `2026-12-27` integration work in `E:\Projects\carambola-integration`.
- **Important non-functional conflict to decide explicitly before merging:** `E:\Projects\carambola` stages **PolyForm Noncommercial 1.0.0** (`LICENSE`, `AboutPrototype`, separate `About Carambola` tray menu item), whereas `E:\Projects\carambola-integration` uses **MIT License** (`AboutSlint` embedded inside `SettingsPrototype`). Decide which license/About presentation is canonical before consolidating.

### Per-Issue Minimal Corrections

#### 1. Manual Update Check
- **Files requiring changes:**
  - `native-app/Cargo.toml` (add `semver`, `Win32_Security_Cryptography`, `Win32_Networking_WinHttp`)
  - `native-app/src/core/updater.rs` (restore from `89b7722`)
  - `native-app/src/core/mod.rs` (declare `#[cfg(target_os = "windows")] pub mod updater;`)
  - `native-app/src/platform/windows_updater.rs` (restore from `89b7722`)
  - `native-app/src/platform/mod.rs` (declare `#[cfg(target_os = "windows")] pub mod windows_updater;`)
  - `native-app/ui/overlay.slint` (restore `updater-supported`, `update-checking`, `check-for-updates()`, and the `"Windows app updates"` / `"Check updates"` row in `SettingsPrototype`)
  - `native-app/src/main.rs` (restore `run_handoff_if_requested()`, `set_updater_supported(...)`, and `on_check_for_updates(...)`)
- **Debug/portable build consideration:** Decide whether `"Check updates"` should stay hidden when `is_installed_copy()` is `false` (current `v1.2` behavior) or remain visible in debug/portable builds (e.g., either always visible and displaying `"Updates are available for the installed copy of Carambola."` on click — note `main.rs` already has that exact message at line 2710 of `carambola-integration`! — or enabled for read-only check in debug builds).
- **Side effects:** Increases `SettingsPrototype` height (`324px` → `420px+` depending on whether startup toggle and About section are included); adds `WinHttp` and `semver` dependencies.
- **Tests needed:** Existing unit tests in `core/updater.rs` + Slint component test asserting `SettingsPrototype` exposes `"Check updates"` when `updater-supported` is `true` (and expected state when `false`).

#### 2. Undo / Redo (`Ctrl+Z` / `Ctrl+Y`)
- **Files requiring changes:**
  - `native-app/src/core/lifecycle.rs`: Add `OverlayShortcut::Undo` and `OverlayShortcut::Redo` and map `("z", false)` / `("y", false)` in `overlay_shortcut()`.
  - `native-app/ui/overlay.slint`: Update `escape-scope` `key-pressed` to match `cb31505` / `carambola-integration` (guard `root.text-entry-visible && text-input.has-focus`, forward `z`/`Z`/`y`/`Y` without Shift to `overlay-shortcut-requested` with `text-input.has-focus`); add `changed text-entry-awaiting-position` focus handoff; preserve `request-text-entry-focus` and `text-entry-content-height` fix from `89b7722`.
  - `native-app/src/main.rs`: Add `Some(OverlayShortcut::Undo) => overlay.invoke_undo_annotation()` and `Some(OverlayShortcut::Redo) => overlay.invoke_redo_annotation()` in `on_overlay_shortcut_requested`.
- **Side effects:** Ensure `Ctrl+Z` / `Ctrl+Y` while typing inside `TextEdit` (`text-input.has-focus == true`) continues to fall through (`reject`) so native text editing undo/redo is not hijacked.
- **Tests needed:**
  - Restore `overlay_undo_redo_shortcuts_route_only_when_text_entry_is_inactive` in `core/lifecycle.rs`.
  - Add an `i-slint-backend-testing` UI integration test dispatching `KeyPressed` for `Ctrl+Z` and `Ctrl+Y` on `OverlayPrototype` in annotation mode (and verifying it does *not* fire while `text-input.has-focus` is `true`).

#### 3. Desktop Notifications
- **Files requiring changes:**
  - `native-app/src/platform/windows_notifications.rs`: Adopt `E:\Projects\carambola-integration`'s implementation (`APP_USER_MODEL_ID = "io.carambola.desktop"`, `"Carambola.lnk"`, long-lived MTA `NotificationWorker`, dedicated STA `ensure_start_menu_shortcut_on_sta` using `SHGetKnownFolderPath(&FOLDERID_Programs)`, advisory `check_notification_setting()`, `shutdown_notification_worker()`, `notification_center_entry_count()`, and `notifications.log` diagnostics).
  - `native-app/src/core/notification_preview.rs`: Add `sweep_stale_preview_files()`.
  - `native-app/src/platform/mod.rs`: Export `initialize_notification_registration()`, `shutdown_notification_worker()`, and `notification_center_entry_count()`.
  - `native-app/src/main.rs`: Call `platform::initialize_notification_registration()` during startup, `platform::shutdown_notification_worker()` after event loop exit, and restore `--test-notification` diagnostic CLI flag.
- **Side effects:** Replaces legacy `"Carambola Screenshot Notifications.lnk"` with `"Carambola.lnk"` pointing to the running executable; in a debug run, `"Carambola.lnk"` will temporarily point at `target\debug\...` until an installed copy runs again.
- **Tests needed:**
  - Restore `notification_identity_preserves_the_existing_windows_registration`, `unreadable_setting_does_not_prevent_windows_show_from_running`, and `stale_preview_sweep_removes_only_carambola_toast_pngs` unit tests.
  - Run manual Windows smoke test (`--test-notification`, Copy screenshot, Save screenshot) and verify `%LOCALAPPDATA%\Carambola\logs\notifications.log` records `accepted_by_windows` and `entry_found`.

---

## Final Assessment

| Issue | Classification | Summary Justification |
|---|---|---|
| **A. Manual Update Check Missing** | **Confirmed regression** *(with intentional debug-build visibility caveat on `v1.2`)* | Entire native updater (`cc995ff`) is absent on `feat/annotation-ux-mouse-interactions` (`cfd8a4c`). Even on `v1.2`/`89b7722`, `is_installed_copy()` intentionally hides the button in debug/portable builds lacking `unins000.exe`. |
| **B. Undo / Redo (`Ctrl+Z` / `Ctrl+Y`) Not Working** | **Confirmed regression** | Annotation history and toolbar buttons work, but `Ctrl+Z`/`Ctrl+Y` keyboard shortcut routing (`cb31505`) is completely missing across `overlay.slint`, `core/lifecycle.rs`, and `main.rs` on `cfd8a4c`. |
| **C. Desktop Notifications Missing (Copy & Save)** | **Confirmed regression** *(runtime OS check also advised)* | Copy and Save still trigger `show_screenshot_notification()`, but `E:\Projects\carambola` runs the defective `91632be` `windows_notifications.rs` lacking the `cb31505` (`Setting()`, AUMID/shortcut, startup registration) and `carambola-integration` (long-lived MTA worker, STA shortcut) fixes. |
