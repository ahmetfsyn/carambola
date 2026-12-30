# Carambola — Project Status Report

| Field | Value |
|---|---|
| Assessment date | 2026-12-27 (local time UTC+03:00; final snapshot 11:21) |
| Repository | `E:\Projects\carambola` (origin: `https://github.com/ahmetfsyn/carambola`) |
| Inspected branch | `feat/annotation-ux-mouse-interactions` |
| Inspected commit | `cfd8a4c681686c96471d4cc5416e3153949745f8` (`cfd8a4c`, 2026-11-09, `fix(ci): guard native release jobs to version tags`) |
| Working tree | **Dirty** — 1 tracked deletion, 7 modified tracked files, 5 untracked items; no staged changes |
| Base branch | `dev` (same commit as `HEAD`; also `origin/dev`); `master` / `origin/master` is `89b7722` (tag `v1.2`) and is **12 commits ahead** of `dev` |
| Audit mode | Read-only inspection. The only file written by this audit is `PROJECT_STATUS.md`. No source, config, dependency, Git, or existing documentation files were changed. |

**Method and limitations**

- Findings below come from direct inspection of the working tree, `git` history/branches/remotes, local test/build commands, and comparison with the `master` branch content via read-only `git show`/`git diff`.
- Remote refs were verified with `git ls-remote --heads origin` (succeeded). GitHub Actions run history and GitHub Releases API state could **not** be verified because the `gh` CLI is not installed in this environment.
- No interactive GUI session was run. Tray behavior, global hotkeys, multi-monitor DPI transitions, WinRT OCR, Windows toast delivery, clipboard interoperability, and the physical "feel" of the new pointer interactions were **not** exercised at runtime. The manual checklist in `native-app/WINDOWS_MANUAL_REGRESSION.md` is still marked pending.
- No release build (`cargo build --release`) and no full website production build (`vite build`) were executed. `npx tsc --noEmit` was executed for the website.
- An untracked `PROJECT_AUDIT_REPORT.md` (dated 2026-12-11, 598 lines) already existed in the working tree. It was treated as prior context, not as authoritative; every finding referenced in this report was re-checked against the current files.
- **Concurrent working-tree change observed:** at the start of the inspection `TODO.md` contained its committed 6-line notification follow-up; by the final snapshot the file existed but was empty (0 bytes) and listed as modified. This change happened during the audit window and was not made by the auditor. All state in this report reflects the final snapshot listed above.

---

## 1. Git Repository & Development Status

### 1.1 Branch, upstream, and base

| Item | Observed state | Evidence |
|---|---|---|
| Current branch | `feat/annotation-ux-mouse-interactions` | `git status`, `git branch -vv` |
| Upstream tracking | **None configured** | `git branch -vv` shows no `[origin/...]` for this branch; `git status --porcelain=v2 --branch` has no `branch.upstream` line |
| Branch tip | `cfd8a4c681686c96471d4cc5416e3153949745f8` | `git rev-parse HEAD` |
| Base branch | `dev` | `git merge-base dev HEAD` = `cfd8a4c…` = `dev` tip; branch is 0 ahead / 0 behind `dev` |
| Relationship to `origin/dev` | Identical tip (`cfd8a4c`) | local tracking ref and `git ls-remote --heads origin` |
| Relationship to `master` / `origin/master` | **0 ahead / 12 behind** `master` (`89b7722`, tag `v1.2`) | `git rev-list --count dev..master` = 12; `git merge-base --is-ancestor dev master` exits 0; `git ls-remote` confirms `refs/heads/master` = `89b7722…` |
| Feature branch on remote | **No** — `feat/annotation-ux-mouse-interactions` is local only | `git branch -a`, `git ls-remote --heads origin` |
| `git describe` | `v1.0.0-25-gcfd8a4c` | tags `v1.0`, `v1.1.0`, `v1.2` live on the `master` lineage and are not reachable from `dev` |

**Base-branch conclusion:** the feature branch was created from `dev` and has **no commits of its own**. Every change in the current development cycle exists only as uncommitted working-tree state. Because `dev` is a direct ancestor of `master`, the branch is also missing 12 `master` commits, including the entire v1.2 installer/updater/startup work and the v1.2 text-annotation fix.

### 1.2 Working tree status (final snapshot)

Staged changes: **none** (`git diff --cached --stat` empty).

| Status | Path | Notes |
|---|---|---|
| `D` (unstaged) | `.github/workflows/deploy-website.yml` | Tracked workflow deleted in working tree; still documented in `PROJECT_STRUCTURE.md:9` and `README.md:106-107` |
| `M` | `TODO.md` | Committed content is 6 lines (open notification-banner issue); working-tree file is now empty (observed changing during audit) |
| `M` | `native-app/src/core/annotation_render.rs` | +160 lines in diff (text measurement, tests) |
| `M` | `native-app/src/core/annotations.rs` | 870 lines changed in diff (move/hit-test/geometry APIs and tests) |
| `M` | `native-app/src/core/mod.rs` | Adds `pub mod interaction;` |
| `M` | `native-app/src/core/workflow_test.rs` | +89 lines (middle-mouse selection move workflow test) |
| `M` | `native-app/src/main.rs` | 1,973 lines changed in diff (pointer pipeline rewrite, UI wiring) |
| `M` | `native-app/ui/overlay.slint` | 446 lines changed in diff (new components, callbacks, compact text editor, icons) |
| `??` (untracked) | `PROJECT_AUDIT_REPORT.md` | Pre-existing prior audit document (2026-12-11), not committed |
| `??` | `native-app/src/core/interaction.rs` | New 681-line core module; required by `core/mod.rs` |
| `??` | `native-app/ui/icons/check.svg`, `move.svg`, `x.svg` | New icons referenced by `overlay.slint` |

`git diff --stat` (tracked files only, final snapshot):

```text
 .github/workflows/deploy-website.yml     |   46 -
 TODO.md                                  |    6 -
 native-app/src/core/annotation_render.rs |  160 ++-
 native-app/src/core/annotations.rs       |  870 ++++++++++++-
 native-app/src/core/mod.rs               |    1 +
 native-app/src/core/workflow_test.rs     |   89 ++
 native-app/src/main.rs                   | 1973 ++++++++++++++++++++----------
 native-app/ui/overlay.slint              |  446 +++++--
 8 files changed, 2743 insertions(+), 848 deletions(-)
```

The untracked `interaction.rs` (681 lines) and three SVG icons are not included in that statistic.

CRLF/LF warnings are emitted by Git for the modified Rust files; the repository has no `.gitattributes`.

### 1.3 What the uncommitted development cycle contains

Based on the working-tree diff and new files, the in-progress work on this branch is primarily an annotation interaction/UX pass:

- **New shared pointer-priority model** in `native-app/src/core/interaction.rs` (untracked): four-tier precedence (toolbar/text editor/dialogs → middle-mouse selection move → `Ctrl+Left` annotation move → normal left drawing/selection/text), `ActivePointerDrag`, hover cursor policy, logical-to-image hit tolerance, compact text-editor geometry helpers, and 9 unit tests.
- **Slint overlay changes** in `native-app/ui/overlay.slint`: new `CompactStyleButton`/`CompactActionButton` components, middle-button and `PointerEventButton` propagation, `control-modifier-changed`, hover/drag cursor properties, icon-only text-editor Confirm/Cancel/Move buttons, default annotation size changed from 3 to 1, and a smaller text-editor layout (`text-entry-content-height` minimum 36px).
- **Main-controller rewrite** in `native-app/src/main.rs`: `handle_canvas_pointer_down/move/up`, `finish_annotation_move_at`, hit-testing helpers, `ActivePointerDrag` ownership, focus/reset changes, and wiring of the new interaction decisions. `SelectionState` holds 14 `Arc<Mutex<…>>`/atomic fields and is accessed with `.lock().expect(...)` 104 times.
- **Annotation core additions** in `native-app/src/core/annotations.rs`: move annotations (`begin/update/finish/cancel_move_annotation`), `AnnotationDocument::update_geometry`, per-type hit testing (`hit_test_direct`, `hit_test_grab_fallback`, `annotation_at`, `text_annotation_at_with_tolerance`), measured text bounds integration, and new unit tests (including Turkish/multiline text and Ctrl-move across annotation types).
- **Text measurement** in `native-app/src/core/annotation_render.rs`: `measure_text_bounds`, Windows GDI `windows_text::measure`, and a test.
- **Workflow regression test** in `native-app/src/core/workflow_test.rs` covering middle-mouse crop move, clamping, coordinate preservation, and pixel/origin checks.
- **Unrelated or undeclared working-tree changes**: deletion of `.github/workflows/deploy-website.yml`; `TODO.md` emptied.

### 1.4 Recent commit history (current branch)

```text
cfd8a4c 2026-11-09 fix(ci): guard native release jobs to version tags   <- HEAD, dev, origin/dev
e2d220e 2026-11-09 feat(native): prepare v1.1.1 release
eee8313 2026-11-09 feat(native): prepare Windows v1.1.0 portable release
246bc6f 2026-11-08 fix: commit screenshot exports before success
91632be 2026-11-08 chore: preserve current dev work
5a7a48f 2026-11-07 feat(overlay): improve annotation toolbar and capture workflow
17d77e2 2026-11-07 Merge pull request #8 from ahmetfsyn:feat/selection-pointer-integration
d4796a9 2026-11-07 Refactor clipboard handling and UI adjustments
89c1da4 2026-11-06 Merge branch 'experiment/overlay-taskbar-delete-tab' into dev
93690cf 2026-11-06 fix(windows): prevent transient overlay taskbar entry
94ecfcf 2026-11-06 Merge pull request #7 from ahmetfsyn:feat/windows-integration-regression-tests
fccf664 2026-11-06 feat: add Windows integration regression tests and manual checklist
```

The newest commit on this branch is from 2026-11-09; all work after that point is uncommitted.

### 1.5 Branches and tags

Local branches (16):

```text
chore/preserve-dev-work-2026-11-08
codex/carambola-v1.0-production-release
codex/native-rust-migration                 [origin/codex/native-rust-migration]
dev                                         [origin/dev]
experiment/overlay-taskbar-delete-tab
feat/annotation-toolbar-multimonitor
feat/annotation-ux-mouse-interactions       (no upstream; current)
feat/auto-update-and-windows-notifications  [origin/feat/auto-update-and-windows-notifications]
feat/dpi-change-synchronization
feat/monitor-aware-capture
feat/native-annotation-completion           [origin/feat/native-annotation-completion]
feat/native-export-clipboard                [origin/feat/native-export-clipboard]
feat/native-hotkey-tray
feat/selection-pointer-integration          [origin/feat/selection-pointer-integration]
feat/windows-integration-regression-tests   [origin/feat/windows-integration-regression-tests]
fix/adobe-overlay-flash
master                                      [origin/master]
```

Remote-only branches reported by `git ls-remote --heads origin`: `feature/carambola-landing-page` (`78cb0e0`), `fix/text-annotation-enter-v0.1.1` (`55dbae8`). Remote heads verified live: `dev` = `cfd8a4c`, `master` = `89b7722`.

Tags (all local tags; sorted by creation date):

| Tag | Target commit | Date | Subject |
|---|---|---|---|
| `v1.2` | `89b7722` (`master`) | 2026-11-11 | Carambola 1.2 |
| `v1.0` | `cb31505` | 2026-11-10 | Carambola 1.0 production release |
| `v1.1.0` | `49715d6` | 2026-11-09 | Carambola Native Windows 1.1.0 |
| `v1.0.0` | `43384cf` | 2026-11-03 | Carambola v1.0.0 |
| `v0.1.2` | `7621527` | 2026-11-02 | Carambola v0.1.2 |
| `v0.1.1` | `564216e` | 2026-11-02 | Carambola 0.1.1 |
| `v0.1.0` | `7a1b557` | 2026-11-01 | Carambola v0.1.0 |

Observations: there is **no `v1.1.1` tag** even though `native-app/Cargo.toml` declares version `1.1.1` and commit `e2d220e` is titled "prepare v1.1.1 release". Tag naming is inconsistent (`v1.0`/`v1.2` two-part vs `v1.0.0`/`v1.1.0` three-part). The latest tag `v1.2` is not contained in the current branch.

### 1.6 Difference between `dev` and `master`

`git diff --name-status dev...master` reports 33 files changed, 2,715 insertions, 181 deletions, including these `master`-only additions/edits:

- Installer: `installer/windows/carambola.iss`, `installer/windows/INSTALLATION.txt`, `scripts/build-windows-installer.ps1`.
- Auto-updater and startup: `native-app/src/core/updater.rs`, `native-app/src/platform/windows_updater.rs`, `native-app/src/platform/windows_startup.rs`, `semver` dependency.
- Release/CI fixes: `.github/workflows/release-native.yml` (295-line change; draft resume, `workflow_dispatch`, step-level `CARGO_TARGET_DIR`, Inno Setup 7.1.1 pin/verification), `.github/workflows/windows-native-tests.yml`.
- UI text fix: `native-app/ui/overlay.slint` text editor minimum height `42px` with `24px` chrome, plus `i-slint-backend-testing` and a headless Slint typing test on `master`.
- Packaging/prep: package renamed `carambola-native` → `carambola`, version `1.2.0`, updated README/RELEASE_NOTES/tools/website text.

Merging the current uncommitted work onto `master` will very likely conflict in `main.rs`, `overlay.slint`, `Cargo.toml`, `Cargo.lock`, `settings.rs`, `lifecycle.rs`, and Windows platform files because both sides edited those files. Conversely, merging without reconciling would drop the v1.2 installer/updater/startup and text-caret fixes from the current line.

---

## 2. Project Overview & Architecture

### 2.1 What Carambola is

Carambola is a lightweight **Windows screenshot and annotation tool** whose active desktop application is a native Rust + Slint program in `native-app/`. Per `README.md` and `ARCHITECTURE.md`, it:

- runs from the Windows notification area with a global capture shortcut (default `Ctrl+Shift+S`);
- captures the monitor under the pointer, lets the user select/move/resize a crop, and annotate it;
- supports pen, arrow, rectangle, triangle, ellipse, text, and mosaic redaction, colors, stroke widths, undo/redo;
- copies the rendered crop to the clipboard or saves it as PNG (default folder or Save As);
- runs local OCR through Windows language packs and copies recognized text to the clipboard;
- shows optional Windows toast notifications with a screenshot preview;
- stores settings in `%APPDATA%\Carambola\settings.json`;
- ships (on `dev`/current branch) as a portable unsigned Windows x64 executable/ZIP, without installer or auto-updater.

A separate static React/Vite marketing website lives in `website/`. `TECHNICAL_DECISIONS.md`, `NATIVE_MIGRATION_PLAN.md`, and `IMPLEMENTATION_PLAN.md` state that the earlier Tauri/React desktop app has been removed from the active project and release path; the tracked repository contains no Tauri source (only ignored build-artifact folders remain in the workspace, see §4 Low/Informational).

### 2.2 Languages, frameworks, dependencies

| Layer | Technology | Evidence |
|---|---|---|
| Application | Rust 2021, single binary crate `carambola-native`, version `1.1.1` | `native-app/Cargo.toml:1-6` |
| UI | Slint `1.18.1` (features: `std`, `backend-winit`, `renderer-femtovg`, `renderer-software`, `accessibility`, `compat-1-2`, `system-tray`, `raw-window-handle-06`, `unstable-winit-030`) | `native-app/Cargo.toml:17-27`; `slint-build 1.18.1` build dep |
| Event loop/windowing | Winit `0.30.13`, vendored and patched via `[patch.crates-io]` | `native-app/Cargo.toml:34-36`, `native-app/vendor/winit-0.30.13/` |
| Windows APIs | `windows = 0.62` (Win32 GDI, DWM, Shell, Dialogs, HiDpi, DataExchange, WinRT `Media_Ocr`, `UI_Notifications`, etc.) | `native-app/Cargo.toml:37-66` |
| Image/PNG | `image = 0.25.10` (`png`, `ico`) | `native-app/Cargo.toml:14` |
| Serialization/logging | `serde`, `serde_json`, `log`, `env_logger` | `native-app/Cargo.toml:12-16` |
| Build | `slint-build`, `cc`, `embed-resource`; `build.rs` compiles Slint UI and generates Windows icon/version resource | `native-app/build.rs`, `native-app/assets/carambola.rc` |
| Non-Windows adapters | macOS `objc2`/`objc2-app-kit`, `arboard`; Linux `arboard`; `macos_vision.m` (Vision framework); bundled-in-source `linux_dialog` (zenity/kdialog) and `linux_ocr` (Tesseract) | `native-app/Cargo.toml:68-75`, `native-app/src/platform/mod.rs` |
| Website | React 18.3, Vite 6.4, TypeScript 5.6 | `website/package.json` |

### 2.3 Repository layout (tracked content)

```text
carambola/
├── .github/workflows/
│   ├── windows-native-tests.yml   # native checks/tests on push & PR
│   └── release-native.yml         # tag-triggered Windows release
│   └── (deploy-website.yml deleted in working tree; present in HEAD)
├── native-app/
│   ├── Cargo.toml / Cargo.lock / build.rs
│   ├── assets/carambola.ico, carambola.rc
│   ├── src/main.rs                # entry + app controller (4,187 lines)
│   ├── src/core/                  # 16 production modules + test-only workflow_test
│   ├── src/platform/              # OS adapters
│   ├── ui/overlay.slint (1,083 lines) + icons/*.svg
│   ├── tools/                     # release metadata checks; taskbar UIA script
│   ├── vendor/winit-0.30.13/      # patched Winit source
│   └── README.md, OCR.md, WINDOWS_MANUAL_REGRESSION.md, RELEASE_NOTES_v1.1.0.md
├── website/                       # independent React/Vite site
├── ARCHITECTURE.md, README.md, RELEASE_NOTES.md, TECHNICAL_DECISIONS.md,
│   IMPLEMENTATION_PLAN.md, NATIVE_MIGRATION_PLAN.md, PROJECT_STRUCTURE.md, TODO.md
```

Ignored/untracked workspace-only content: `src-tauri/target-*` (multiple old Tauri build directories; no Tauri source or manifest remains), `native-app/target*`, root `node_modules/`, `dist/`, `release-artifacts/` (local zipped/installer artifacts for v1.0–v1.2). These are untracked build artifacts and not part of the repository.

### 2.4 Architecture and module map

Carambola is a single Win32/Slint process with three main layers plus worker threads:

1. **Application controller — `native-app/src/main.rs` (4,187 lines)**
   - `main()` at `main.rs:2379` initializes logging, acquires a named-mutex single-instance guard (`windows.rs:10-38`), applies Per-Monitor-V2 DPI awareness, starts optional window diagnostics, selects the Slint `winit` backend with the **software** renderer (`main.rs:2405-2415`, `renderer_name("software")`), and creates two Slint components: `OverlayPrototype` (fullscreen transparent capture/annotation overlay) and `SettingsPrototype` (settings window) from `ui/overlay.slint`.
   - Loads `AppSettings`, wires all Slint callbacks (capture, pointer, toolbar, text editing, export, OCR, settings), starts `platform::tray::TrayService` on a dedicated Win32 message-pump thread (`main.rs:3822-3930`), registers the global capture hotkey, then enters `slint::run_event_loop_until_quit()` (`main.rs:3955`).
   - `SelectionState` (`main.rs:535-551`) is the shared state object. It is cloned into every callback and contains 14 `Arc<Mutex<…>>` fields (`frame`, `crop`, `bounds`, `geometry`, `active_kind`, `active_drag`, `last_pointer`, `viewport`, `editor`, `text_position`, `text_awaiting_position`, `ocr_cancellation`, `toolbar_snapshot`, `toolbar_drag`) plus `closing: Arc<AtomicBool>` and `session: CaptureSession`. Callbacks run on the Slint UI thread; worker results return through `slint::invoke_from_event_loop`.
   - Screen capture runs on a `thread::spawn` worker (`main.rs:2704-2904`); export/copy/save run on separate one-shot worker threads (`main.rs:407-474`); OCR runs on a separate thread (`main.rs:3608-3676`); toast delivery spawns another short-lived thread after the overlay hides (`main.rs:173-183`).
   - A Winit window-event hook (`main.rs:2150-2327`) handles `Focused(false)`, `ModifiersChanged`, and `ScaleFactorChanged`, cancelling active gestures and re-projecting selection/toolbar/text-editor geometry on DPI changes.

2. **UI — `native-app/ui/overlay.slint` (1,083 lines)**
   - `OverlayPrototype` (`overlay.slint:156+`) defines the transparent fullscreen window: captured-image layer, four selection-mask rectangles, eight `SelectionHandle` controls, annotation image, floating toolbar (tool cycle, undo/redo, OCR, copy, save, clear, color picker, size menu, drag handle), compact text-editor panel, confirmation dialog, export status/busy overlays, keyboard shortcut handling, and callbacks into Rust.
   - `SettingsPrototype` (`overlay.slint:937+`) defines the settings window: save folder, shortcut capture/recording, notification toggle, close button.
   - The UI never calls platform APIs directly; it communicates only through Slint properties and callbacks (e.g., `pointer-down`, `pointer-move`, `pointer-up`, `crop-selection-pointer-event`, `toolbar-pointer-event`, `submit-text`, `save-png`, `copy-image`, `recognize-text`, `request-capture`, `overlay-shortcut-requested`).

3. **Core domain — `native-app/src/core/` (platform-independent logic; one Windows GDI exception)**
   - `frame.rs`: immutable `CapturedFrame` (validated RGBA buffer, physical pixel crop, desktop origin/display metadata), `from_bgra32`, `with_display_metadata`.
   - `display.rs`: monitor metadata (`DisplayMetadata`), physical bounds, DPI projection, display selection.
   - `geometry.rs`: logical↔physical coordinate contracts (`FrameViewport`, `ViewportToFrame`, `LogicalRect`) with DPI-change resynchronization.
   - `selection.rs`: selection drag/resize state machine, handle hit testing, clamping.
   - `annotations.rs` (2,701 lines): annotation types, validation, document with undo/redo history, drafts, text styles, hit testing, move/edit APIs, annotation editor.
   - `annotation_render.rs` (1,457 lines): software rasterizer for pen/arrow/shapes/mosaic/text; Windows GDI text drawing and measurement under `#[cfg(target_os = "windows")]`, bitmap-font fallback elsewhere; `render_composite`.
   - `interaction.rs` (681 lines, untracked/uncommitted): pointer-priority model and compact text-editor geometry helpers.
   - `lifecycle.rs`: app/tray command enums, overlay shortcut resolution, close policy, tray resource ownership.
   - `session.rs`: atomic capture-session state gate (`IDLE`/`CAPTURING`/`SELECTING`/`ANNOTATING`/`SAVING`).
   - `settings.rs`: `AppSettings` load/save, settings path, save-directory validation, rollback-safe shortcut change flow.
   - `hotkey.rs`: hotkey config, validation, legacy normalization, recording conversion, display, registration-state classification.
   - `export.rs`: PNG encoding and file write via `atomic_file`, PNG extension handling, default filename.
   - `atomic_file.rs`: same-directory `O_CREAT|O_EXCL` temp file → `sync_all` → drop → rename.
   - `clipboard.rs`: top-down 32-bit `CF_DIBV5` byte builder with checked arithmetic.
   - `notification_preview.rs`: 364×180 thumbnail generation, temporary preview file lifetime guard, `file:///` URI builder.
   - `ocr.rs`: OCR result normalization and clipboard/notification completion policy.
   - `workflow_test.rs` (test-only): cross-module display/DPI/selection/crop workflows.

4. **Platform adapters — `native-app/src/platform/`**
   - `mod.rs`: compile-time adapter selection (`windows`, `macos`, Linux inline modules) and public facade (`capture_display`, `show_notification`, `show_screenshot_notification`, `enumerate_displays`, `copy_*_to_clipboard`, `recognize_text`, `save_png_dialog`, `pick_save_directory`, diagnostics tracing).
   - `windows.rs` (1,107 lines): single-instance mutex, DPI init, monitor enumeration (`EnumDisplayMonitors`/`GetMonitorInfoW`), GDI capture (`BitBlt` + `GetDIBits`), DWM flush, clipboard (`CF_DIBV5` image and Unicode text with RAII `HGLOBAL` ownership), legacy Save As/folder dialogs, WinRT OCR, hotkey layout resolution, overlay/settings activation, Settings window background customization, opt-in cursor diagnostics.
   - `tray.rs` (1,049 lines): dedicated Win32 tray thread, hidden `CarambolaNativeTrayHost` window, `Shell_NotifyIconW` icon/menu, `TrackPopupMenu` menu, `RegisterHotKey` hotkey management (configured shortcut + layout-aware `Alt+Backtick`), Explorer-restart `TaskbarCreated` recovery, tray balloon notifications.
   - `windows_notifications.rs` (314 lines): WinRT `ToastNotification` pipeline, Start Menu `.lnk` with `AppUserModelId`, XML escaping, pending-notification cleanup map.
   - `taskbar.rs`: `ITaskbarList::DeleteTab` helper for hiding the overlay from the taskbar, with a deferred retry helper.
   - `window_diagnostics.rs` (1,028 lines): opt-in WinEvent-hook and native-window lifecycle trace logger.
   - `macos.rs` + `macos_vision.m`: AppKit/AppleScript notification/file-picker helpers and Vision OCR; screen capture returns "not implemented".
   - Linux adapters (inline in `platform/mod.rs`): `arboard` clipboard, zenity/kdialog file dialogs, Tesseract OCR via stdin/stdout; no screen-capture implementation (falls through to an error).

### 2.5 Data flow

```mermaid
flowchart LR
    U[User: hotkey / tray] --> T[Tray thread<br/>tray.rs]
    T -->|invoke_from_event_loop| M[Slint UI callback<br/>main.rs]
    M -->|worker thread| C[prepare_capture + capture_display<br/>windows.rs: GDI BitBlt/GetDIBits]
    C -->|CapturedFrame RGBA| I[Overlay window<br/>frame pixels + logical viewport]
    I --> S[Crop selection + annotation editor<br/>selection.rs / annotations.rs / interaction.rs]
    S -->|pointer moves| R[annotation_render::render_composite<br/>software rasterizer on UI thread]
    R --> I
    S -->|Copy| CW[worker thread: render + clipboard<br/>windows.rs CF_DIBV5]
    S -->|Save / Save As| SW[worker thread: render + PNG<br/>export.rs + atomic_file.rs]
    S -->|OCR| OW[worker thread: windows.rs recognize_text<br/>Windows.Media.Ocr]
    OW -->|nonempty text| CL[Clipboard text]
    CW --> N[Toast notification thread<br/>windows_notifications.rs]
    SW --> N
    OW --> N
    N --> P[Temp preview PNG in %TEMP%\Carambola\ToastPreviews]
    SET[SettingsPrototype<br/>overlay.slint] <-->|callbacks| SS[settings.rs<br/>%APPDATA%\Carambola\settings.json]
```

Notable data-flow properties:

- Captured frames and annotations stay in memory in physical pixels; pixel-crop buffers are immutable (`CapturedFrame`), annotations store crop-relative coordinates. Display metadata (id, physical bounds, effective DPI, primary flag) travels with the frame and is re-validated against the live monitor topology before the overlay is shown (`main.rs:2752-2777`).
- The overlay UI renders the CPU-rendered annotation composite as a Slint image (`overlay.set_annotation_image(...)`); every preview change re-renders the full crop synchronously on the UI thread.
- Copy, Save, and OCR each claim a shared `export_busy: AtomicBool` gate, run on worker threads, and return to the UI thread via `slint::invoke_from_event_loop`. **OCR reuses the same `export_busy` flag** as exports and sets `ocr_in_progress`.
- After successful Copy/Save/OCR, a 160 ms fade-out hides the overlay, clears session state, then (if notifications are enabled) waits 100 ms and spawns a thread to submit the toast with a thumbnail preview.

---

## 3. Feature Implementation Status

Statuses use the requested categories. "Implemented" means code and tests exist and the core path was inspected; it does not mean hardware validation was performed.

| # | Feature | Status | Current implementation and evidence | Missing / incomplete / risk |
|---|---|---|---|---|
| 1 | Single-instance guard | **Implemented** | Named mutex `Local\Carambola.Native.…` via `CreateMutexW`/`ERROR_ALREADY_EXISTS`, RAII `SingleInstanceGuard` (`windows.rs:10-38`); test passes | `ERROR_ACCESS_DENIED` (e.g., elevated instance) is returned as fatal error instead of clean exit (`windows.rs:13-38`) |
| 2 | Notification-area icon, menu, exit | **Broken or potentially problematic** | Dedicated tray thread, hidden window, `Shell_NotifyIconW`, `TrackPopupMenu` menu with New Screenshot/Settings/Exit, `TaskbarCreated` recovery, balloon helper (`tray.rs`; started `main.rs:3822-3930`) | Raw-pointer aliasing UB and modal-menu re-entrancy (`tray.rs:578-593, 851-1010`), no `WM_NCDESTROY`; `Drop` can block on `worker.join()` while menu is open (`tray.rs:221-235`); 500 ms idle polling timer (`tray.rs:326-329`) |
| 3 | Global capture hotkey + Settings rebinding | **Broken or potentially problematic** | Default `Ctrl+Shift+S`; layout-aware `key_character` resolution via `VkKeyScanExW` (`windows.rs:46-113`, `hotkey.rs:64-95`); hotkey replace flow with rollback (`settings.rs:118-146`, `tray.rs:171-212, 374-419`); 7 hotkey tests | Re-recording `Ctrl+Shift+S` compares uppercase `'S'` (83) against normalized `'s'` (115) and registers the same combo against itself → `ERROR_HOTKEY_ALREADY_REGISTERED` (`hotkey.rs:54-95`, `tray.rs:383`, `windows.rs:46-113`); Caps Lock uppercase recording rejected by `VkKeyScanExW`; unconditional `Alt+Backtick` registration maps to `Alt+,` on Turkish-Q (`tray.rs:256-330, 649`; test at `1036-1041`); validation allows both key fields and mouse-button VKs (`hotkey.rs:29-50, 130-137`) |
| 4 | Monitor-under-pointer capture (Windows) | **Implemented** (not physically verified) | `display_at_cursor` + `capture_display` GDI `BitBlt`/`GetDIBits` into `CapturedFrame` (`windows.rs:847-997`); DWM flush (`windows.rs:1000-1004`); display re-validation in worker (`main.rs:2693-2786`); Win32 monitor enumeration test passes | `DwmFlush` failure aborts capture; `Fullscreen(None)` relies on pre-positioning hidden HWND (`main.rs:2782-2846`); protected surfaces/HDR behavior inherits GDI limits; manual checklist pending |
| 5 | Crop selection: create, move, resize, DPI sync | **Implemented** (with caveats) | Selection FSM and hit tests in `selection.rs` (14 tests); pointer handling in `main.rs`; `ScaleFactorChanged` handler (`main.rs:2150-2327`); 4 workflow tests including 125% DPI and mixed scale | **Resizing** a crop does not translate/clip existing annotations (`main.rs:1469-1516` only resets editor on `Create`); `ViewportToFrame::validate(1.0)` fixed physical-pixel tolerance can reject 175%–300% DPIs (`geometry.rs:73-88, 132-150`); middle-mouse move is uncommitted |
| 6 | Multi-monitor layout handling | **Implemented** (partially verified) | `enumerate_displays`, `select_display`, negative desktop origins, `DisplayMetadata` (`display.rs`, `windows.rs:720-845`); workflow test covers negative origins and DPI transitions; Win32 enumeration test passes on this machine | Physical left/above monitors, monitor disconnect/rearrange, mixed-DPI fullscreen placement only in manual checklist (`WINDOWS_MANUAL_REGRESSION.md:5-22`) |
| 7 | Annotation tools: pen, arrow, rectangle, triangle, ellipse, text, mosaic | **Implemented** (with defects) | Geometry/validation/document history in `annotations.rs`; software rasterizer in `annotation_render.rs`; toolbar tool cycle in `overlay.slint`; 27 + 17 tests | Missing `GdiFlush()` before reading DIB text pixels (`annotation_render.rs:670-688`); full-crop DIB allocation/scan per text annotation (`538-573, 611, 676-688`); GDI DC/font creation on every text hit-test (`421-520`); text drag clamp jump (`annotations.rs:387-403`); stale draft z-order (`1581, 1596`); zero-size mosaic click returns error (`1568-1573`); shape/ellipse overdraw |
| 8 | New mouse interaction model (middle-drag selection, `Ctrl+Left` annotation move, Text drag-vs-edit, hover cursor) | **In progress** | Uncommitted `core/interaction.rs` (priority model, `ActivePointerDrag`, hit tolerance, cursor policy) + wiring in `main.rs:1589-2148` and `overlay.slint`; 9 interaction tests, 4 annotation-move tests, 1 workflow test | Not committed; `interaction.rs` untracked; physical feel untested; hover cursor contradicts click priority near resize handles (`interaction.rs:219-267`); hover still runs dual hit tests on every mouse move (`main.rs:740-745`) |
| 9 | Undo / redo / clear annotations | **Implemented** | `AnnotationDocument` history with Added/Modified/Deleted actions (`annotations.rs:926-…`); `update_geometry` integrates moves; UI buttons bound to can-undo/redo/clear; tests | Clear is exposed via `can_delete_last()` (`main.rs:2348`, `annotations.rs:1506-1520`); single-item delete API unused; draft previews can render under mosaic after undo (M2) |
| 10 | Compact text annotation editor (multiline, bold/italic/alignment, move/reposition, icon buttons) | **In progress** | Uncommitted `overlay.slint:645-804` (icon-only Confirm/Cancel/Move with new SVGs, compact style buttons), `interaction.rs:295-355`, text draft/move APIs in `annotations.rs`, callbacks in `main.rs` | 36px minimum height assumes too little Slint Fluent chrome (master verified 24px chrome / 42px minimum); color/size pickers steal focus from editor (`main.rs:3268, 3293`); Reposition message immediately overwritten (`main.rs:1711-1712`); `begin_move_annotation` does not clear `text_draft` (`annotations.rs:1355-1376`); only substring tests, no headless Slint test |
| 11 | Annotation color and stroke-size controls | **Implemented** | 5 colors (`overlay.slint:560`), 5 size levels, default size 1 (uncommitted change), 5-level stroke widths; controls synced in `sync_annotation_controls` (`main.rs:662-665`) | Color/size selection calls `focus-selection` unconditionally, moving keyboard focus to the escape scope while the text editor is open (`main.rs:3247-3294`, `overlay.slint:250`) |
| 12 | Copy rendered image to clipboard | **Implemented** | Worker renders composite then `copy_image_to_clipboard` (`main.rs:3725-3787`; `windows.rs:489-531`); RAII `ClipboardMemory`; `CF_DIBV5` builder with checked math (`clipboard.rs`); 2 tests | `OpenClipboard` has no retry (`windows.rs:460-490`); only top-down `BI_BITFIELDS` DIBV5 published (no bottom-up `BI_RGB`/`PNG` fallback) |
| 13 | Save PNG to default folder and Save As | **Implemented** (with edge defects) | Render + PNG encode + atomic write on worker thread (`main.rs:245-474`, `export.rs`, `atomic_file.rs`); default file naming; Save As via `GetSaveFileNameW` (`windows.rs:286-358`); 7 export + 3 atomic tests | `ensure_png_extension` rejects dotted stems like `report.v1.2` and accepts empty path (`export.rs:27-36`); Save As finds owner by window title (`windows.rs:299`); initial dir loses non-UTF-8 paths (`windows.rs:311-318`); rename has no transient-sharing retry (`atomic_file.rs:45-49`); default PNG compression |
| 14 | OCR (Windows.Media.Ocr) | **Partially implemented** | Core result/normalization/completion policy with 6 tests (`ocr.rs`); background thread (`main.rs:3551-3676`); WinRT `OcrEngine` call (`windows.rs:582-628`); copies nonempty text, notifies, preserves clipboard on empty/error | **No `RoInitialize` in `recognize_text`** (only notifications call it) → `CO_E_NOTINITIALIZED` risk; no `OcrEngine::MaxImageDimension()` handling (large 4K/ultrawide crops can fail); unchecked `width as i32` casts; `SoftwareBitmap` not explicitly closed; Windows OCR path not exercised by unit tests |
| 15 | Settings window | **Implemented** (with defects) | `SettingsPrototype` (`overlay.slint:937+`); load/save, atomic persistence, folder validation, shortcut change rollback (`settings.rs`); tests; callbacks `main.rs:2450-2622` | Shortcut self-conflict; folder picker uses `SHBrowseForFolderW` with `BIF_NEWDIALOGSTYLE` without STA COM init, 64KB stack buffer and 260-char path truncation (`windows.rs:360-438`, `main.rs:2409`); load TOCTOU; empty `APPDATA=""` yields relative path; read-only folder not detected; hardcoded `%USERPROFILE%\Pictures` misses redirected Known Folder |
| 16 | Windows toast notifications with screenshot preview | **Partially implemented** | WinRT `ToastNotification` with hero image (`windows_notifications.rs`), temp preview (364×180 PNG, lifetime guard) (`notification_preview.rs`), post-close scheduling (`main.rs:170-184`); 3 notification + 4 preview tests (XML escape, AppUser ID, thumbnail, cleanup) | WinRT MTA torn down per notification while `ToastNotification` objects stay in `static PENDING_NOTIFICATIONS` (`windows_notifications.rs:38, 52-67, 87-170`); `IShellLinkW` created on MTA thread and `.lnk` rewritten on every export with hardcoded `%APPDATA%` (`181-246`); temp PNGs can leak on crash/exit; **HEAD `TODO.md` records an unresolved user report that the notification banner does not appear** |
| 17 | Opt-in window diagnostics | **Implemented** (with risk) | `window_diagnostics.rs` (1,028 lines): enabled by `--features window-diagnostics` or `CARAMBOLA_WINDOW_DIAGNOSTICS=1`; WinEvent hooks; logs to `%LOCALAPPDATA%\Carambola\diagnostics\window-lifecycle.log` (fallback `%TEMP%`); README privacy warning | Tray thread uses `trace_native_operation` around menu operations, which enumerates process windows and reads titles with synchronous `GetWindowTextW` (`tray.rs:944, 981, 986, 1003`; `window_diagnostics.rs:301-318, 959-964`) while UI thread can block on `SendMessageW` to tray (`tray.rs:183-192`) → AB-BA deadlock risk; file itself warns a full process snapshot can deadlock on the tray worker (`window_diagnostics.rs:334-335`) |
| 18 | Installer, auto-updater, startup registration, code signing | **Planned / Not implemented** on this branch | Not present in `dev`/current tree. `master` (`v1.2`) contains Inno Setup files, `core/updater.rs`, `platform/windows_updater.rs`, `platform/windows_startup.rs`, and upgraded release workflow | Current branch lacks all of these; code signing is absent on both lines (README states unsigned); updater on master was not deep-audited in this pass |
| 19 | macOS / Linux support | **Planned / Not implemented** | `platform/mod.rs` exposes `arboard` clipboard, zenity/kdialog dialogs, Tesseract OCR; `macos.rs` has AppleScript notification/pickers and Vision OCR (`macos_vision.m`) | `macos.rs:9-14` capture returns "not implemented yet"; `platform/mod.rs::capture_display` has no Linux capture branch; `macos.rs:1` says AppKit integration is a later phase; not supportable targets per docs |
| 20 | Marketing website (`website/`) | **Implemented** (with drift) | Static React/Vite site with EN/TR copy and GitHub Releases links; `npx tsc --noEmit` passes | Copy advertises "eight annotation colors" vs 5 in the app (`App.tsx:25` vs `overlay.slint:560`) and "Capture Screen" vs tray menu "New Screenshot" (`App.tsx:28` vs `tray.rs:952`); footer says no license selected (`App.tsx:32, 60`); deploy workflow deleted in working tree |
| 21 | Documentation | **Partially implemented** | `README.md`, `ARCHITECTURE.md`, `TECHNICAL_DECISIONS.md`, `native-app/README.md`, `OCR.md`, `IMPLEMENTATION_PLAN.md`, `NATIVE_MIGRATION_PLAN.md` accurately describe the native-only v1.1.1 scope and privacy boundaries | `WINDOWS_MANUAL_REGRESSION.md` still references "Phase 8.4", "primary monitor" capture, and a "Done" button (`:3, :10, :27`) and has no checks for middle-drag / `Ctrl+Left` move / Text drag-vs-edit; `PROJECT_STRUCTURE.md:9` lists the deleted deploy workflow; no docs describe `interaction.rs` or the in-progress model; `IMPLEMENTATION_PLAN.md:19-21` references `TODO.md` content that is now empty in the working tree |

---

## 4. Technical Quality & Potential Issues

Severity reflects practical impact on the current branch and next release. "Confirmed" means verified in source or by command; "inferred/risk" means code-level evidence supports the failure scenario but it was not reproduced at runtime.

Summary: **5 Critical, 14 High, 18 Medium, 8 Low/Informational.**

### 4.1 Critical

**C1 — Feature work is uncommitted on a stale base branch (confirmed)**
- **Evidence:** `feat/annotation-ux-mouse-interactions` has 0 commits ahead of `dev` and no upstream; all UX work (including untracked `core/interaction.rs` and 3 SVG icons required to compile the SPA) exists only in the working tree. `master`/`origin/master` (`89b7722`) is 12 commits ahead and contains the installer, updater, startup manager, release-workflow fixes, package rename, and text editor fix. `dev` is an ancestor of `master`.
- **Impact:** any accidental reset/clean loses the only copy of the new feature; merging directly into current `master` will conflict heavily and can silently drop v1.2 features; the branch cannot be built/reviewed from a commit hash. The unstaged deletion of `deploy-website.yml` and empty `TODO.md` are mixed into the same working tree.
- **Action:** commit or stash work intentionally, fast-forward/merge `master` into `dev`, rebase/cherry-pick the work onto the synced base, resolve conflicts, and restore/re-decide the website workflow.

**C2 — Rust aliasing UB and modal re-entrancy in the Win32 tray window procedure (confirmed by code; runtime not reproduced)**
- **Evidence:** `tray.rs:578` allocates `let mut state = Box::new(TrayState {…})`; `tray.rs:593` derives `*mut TrayState` from `&mut *state` and passes it as `lpCreateParams` (stored in `GWLP_USERDATA` at `846`). The code mutates through the `Box` afterwards (`state.notify_data.hWnd = window` at `640`, hotkey state at `657-677`, etc.), invalidating derived raw pointers under Rust's aliasing model. In `tray_window_proc`, `&mut *state_pointer` is created for several messages (`864, 878-879, 884, 902`) while `show_tray_menu(window, &*state_pointer)` (`908, 933`) calls `TrackPopupMenu` (`991`), which runs a nested modal message loop on the same thread. While the menu is open, the 500 ms `WM_TIMER` (`877-880`), `WM_INPUTLANGCHANGE`, `TRAY_UPDATE_HOTKEY_MESSAGE` (`862-874`), `WM_HOTKEY` (`883-899`), or `TaskbarCreated` (`901-906`) re-enters and creates `&mut TrayState` while `show_tray_menu` still holds `&TrayState` and dereferences it after `TrackPopupMenu` returns (`1005-1007`). `WM_NCDESTROY` is never handled and `GWLP_USERDATA` is never cleared.
- **Impact:** undefined behavior (LLVM `noalias` miscompilation, torn state) triggered by simply keeping the tray menu open longer than 500 ms; layout refresh timers make this common on non-US keyboard layouts.
- **Action:** store `Box::into_raw(Box::new(RefCell::new(TrayState)))`, never touch a local `Box` after deriving the pointer, clear `GWLP_USERDATA` and reclaim in `WM_NCDESTROY`, drop the borrow before `TrackPopupMenu` by cloning the needed values, and add a `menu_open` re-entrancy guard.

**C3 — WinRT MTA is torn down while `ToastNotification` COM objects remain alive in a static map (confirmed by code; runtime not reproduced)**
- **Evidence:** `windows_notifications.rs:38` stores `PENDING_NOTIFICATIONS: OnceLock<Mutex<HashMap<u64, PendingNotification>>>` containing `_toast: ToastNotification` and `_preview: TempPreviewFile`. Each notification is submitted from a fresh thread (`main.rs:174`) that constructs `ComApartment` (`RoInitialize(RO_INIT_MULTITHREADED)`), attaches Activated/Dismissed/Failed delegates (`windows_notifications.rs:127-152`), stores the toast in the static map (`154-164`), calls `notifier.Show(&toast)` (`165`), and returns; `ComApartment::drop` then calls `RoUninitialize()` (`63-66`) while live WinRT proxies/delegates remain in the static map.
- **Impact:** callbacks may never fire (leaking COM objects and `%TEMP%\Carambola\ToastPreviews\carambola-toast-*.png` screenshot thumbnails permanently) or release COM objects after apartment teardown, risking an access violation at process shutdown; `OnceLock`/statics never run their destructors at exit anyway.
- **Action:** use one long-lived MTA worker thread fed by a channel, keep `RoInitialize` alive for the process lifetime, drain pending notifications before uninitialize on shutdown, and sweep stale `carambola-toast-*.png` files at startup.

**C4 — Slint 1.18.1 license non-compliance for distributed binaries (confirmed)**
- **Evidence:** `native-app/Cargo.toml:17-30` depends on `slint = 1.18.1` and `slint-build = 1.18.1`. The local Cargo registry metadata for `slint-1.18.1` declares `license = "GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0"`. The repository has **no top-level `LICENSE` file** (`Test-Path LICENSE` false), `Cargo.toml` has no `license` field, `README.md:125-126` states "No particular license or reuse right is implied", and `website/src/App.tsx:32,60` displays "No license has been selected yet." No Slint attribution/license notice appears in `overlay.slint` or the Settings window.
- **Impact:** publishing compiled Windows binaries without complying with GPL-3.0 (source + license) or Slint Royalty-Free 2.0 (required attribution) or a commercial license creates direct legal exposure and contradicts the project's own "no license" statements.
- **Action:** choose and document one compliant path immediately (e.g., add a `LICENSE` and `Cargo.toml` `license` matching GPL-3.0-only, or add the required Slint Royalty-Free 2.0 attribution in Settings/About plus README/website) and enforce it with `cargo-deny`.

**C5 — `.github/workflows/release-native.yml` has deterministic failure bugs on this branch (confirmed by inspection; not executed in Actions)**
- **Evidence:**
  1. `release-native.yml:24` uses `${{ runner.temp }}` in **job-level** `env:`. GitHub Actions makes the `runner` context available only in step-level contexts/env, not `jobs.<id>.env`, so the workflow expression is invalid.
  2. `release-native.yml:46-51` runs `gh api "repos/.../releases/tags/$TAG" 2>&1` expecting a 404 for a new release. The non-zero exit sets `$LASTEXITCODE`; the `if` checks (`$LASTEXITCODE -eq 0`, 404 match) do not reset it, and because that is the final native command in the `pwsh` step, the step exits with the non-zero code and fails.
  3. `release-native.yml:136` queries `/releases/tags/$TAG` after creating a **draft** release (`--draft` at `116`). GitHub's tag endpoint does not return drafts (404); `ConvertFrom-Json` then yields `$null` and `if (!$release.draft)` throws "The release must remain a draft…" deterministically.
- **Impact:** any `v*.*.*` tag pushed from `dev`/this branch cannot produce a published release. `master`'s version of the workflow (`git show master:.github/workflows/release-native.yml`) fixes these (step-level `CARGO_TARGET_DIR`, release-list lookup, draft resume, `workflow_dispatch`) and adds Inno Setup packaging, confirming the fix exists elsewhere but is not in this branch.
- **Action:** reconcile with the `master` workflow (or re-land the fixes) before cutting any tag; then dry-run via `workflow_dispatch` once merged.

### 4.2 High

**H1 — Compact text editor retains the 36px height that leaves a ~12px inner `TextEdit` viewport under Slint Fluent (confirmed constants; runtime viewport not measured on this branch)**
- **Evidence:** `overlay.slint:210` sets `text-entry-content-height: max(36px, min(108px, 18px + root.text-entry-line-count * 18px))`; `interaction.rs:39-44, 311-320` mirrors this. `main.rs:4164-4181` tests only that the `.slint` **source string** contains `max(36px, min(108px` (and icon paths), not the rendered viewport. On `master`, commit `89b7722` changed the formula to `max(42px, min(132px, 24px + line_count * 18px))` (`git show master:native-app/ui/overlay.slint` line 107) and added an `i-slint-backend-testing` test that types Turkish/multiline text and asserts the `TextEdit` inner viewport is tall enough (master `main.rs` test `text_editor_provides_a_visible_viewport_and_accepts_unicode_and_multiline_input`, asserting `text_entry_input_viewport_height() >= 36.0` for two lines). With master's verified 24px Fluent chrome model, 36px total height leaves ~12px for 13px text.
- **Impact:** single-line typing in the compact editor can be vertically clipped or scroll-fight on Windows; the branch's source-text test gives false confidence and actively locks in the wrong constant.
- **Action:** adopt the 42px/24px-chrome formula in both `.slint` and `interaction.rs`, port master's `i-slint-backend-testing` headless tests, and delete/replace the substring assertion.

**H2 — Missing `GdiFlush()` before CPU reads of `CreateDIBSection` memory after `TextOutW` (confirmed)**
- **Evidence:** `annotation_render.rs:670` calls `TextOutW` in a loop; lines `675-688` immediately read and blend `dib` (the DIB section bits) without `GdiFlush()`. `rg GdiFlush native-app/src` returns no matches.
- **Impact:** Windows GDI batches drawing; the `CreateDIBSection` contract requires `GdiFlush()` before reading `ppvBits`. Text may render blank, partially, or truncated in previews/exports on some systems/drivers.
- **Action:** call `GdiFlush()` after the `TextOutW` loop before scanning `dib`.

**H3 — Uncached GDI DC/font creation on every mouse-move hover and drag tick (confirmed; performance)**
- **Evidence:** `update_hover_cursor` (`main.rs:740-745`) calls `hit_test_annotations_at_logical` on **every** canvas move while annotation mode is active, regardless of whether Ctrl is held or the active tool is Text. That function calls both `editor.annotation_at` and `editor.text_annotation_at_with_tolerance` (`main.rs:713-716`), each doing direct + grab-fallback passes over annotations (`annotations.rs:1289-1352`). Text hit tests and `translate_clamped` call `text_style.measured_bounds_for` (`annotations.rs:174-176, 392, 654-662, 677-684`), which calls `annotation_render::measure_text_bounds` → `windows_text::measure` (`annotation_render.rs:16-23, 421-520`), creating and deleting a `CreateCompatibleDC` + `CreateFontW` per text annotation per pass. During a text drag, `update_move_annotation` → `translate_clamped` repeats the measurement every move event (`annotations.rs:1380-1397`).
- **Impact:** with multiple text annotations, a 500–1000 Hz mouse can cause dozens to hundreds of GDI DC/font create/destroy cycles per second on the UI thread, producing cursor lag and kernel GDI contention, especially on 4K/multi-monitor setups.
- **Action:** cache measured bounds on `Annotation`/`TextStyle` (invalidate only when text/style changes), skip text hit-testing on hover when the move modifier is not held and the tool is not Text, and merge `annotation_at`/`text_annotation_at` passes.

**H4 — Full-crop `CreateDIBSection` allocation, zero-fill, and full-image scan for every text annotation (confirmed; performance)**
- **Evidence:** `annotation_render.rs:538-573` computes `byte_len` from the entire `layer.width * layer.height`, allocates a DIB of that full size, and zeroes it (`611`); after drawing a small text block it iterates every pixel of `layer` paired with every DIB pixel (`676-688`). This runs for every text annotation on every preview render.
- **Impact:** at 3840×2160 a single text annotation allocates/zeroes/scans ~33 MB per render (in addition to `render_composite`'s `source.pixels().to_vec()` clone at `169`); five text annotations during drag/typing churn hundreds of MB per second on the UI thread.
- **Action:** measure the text bounding box, clip to layer bounds, size the DIB only to the clipped sub-rectangle, draw with an offset, `GdiFlush()`, and blend only that sub-rectangle.

**H5 — Changing annotation color or size while the text editor is open steals keyboard focus (confirmed)**
- **Evidence:** `main.rs:3247-3269` (`on_annotation_color_changed`) and `3273-3294` (`on_annotation_size_level_selected`) unconditionally call `overlay.invoke_focus_selection()`; `overlay.slint:250` implements `focus-selection => { escape-scope.focus(); }`. Both controls remain enabled while `text-entry-visible` is true so users can style text drafts. There is no callback that re-focuses `text-input`; focus only moves to `text-input` in the `text-entry-visible`/`text-entry-awaiting-position` change handlers (`overlay.slint:257-261`).
- **Impact:** typing after picking a color/size is silently lost (or triggers overlay shortcuts) because focus moved off the `TextEdit`. Same class of issue after `show_text_editor` when visibility stays true-to-true (e.g., reposition flow).
- **Action:** add `callback focus-text-input()`/`text-input.focus()` and call it when the text editor is open and not awaiting position, instead of `invoke_focus_selection()`; add headless tests asserting focus retention.

**H6 — Resizing the crop selection with existing annotations shifts or silently drops them (confirmed)**
- **Evidence:** `finish_selection_gesture` (`main.rs:1469-1516`) only resets `state.editor` for `GestureKind::Create` (`1470-1495`); for `GestureKind::Resize(_)` it commits the new crop and bounds without translating or clipping annotations, which are crop-relative (`(0..crop.width, 0..crop.height)`). `Annotation::validate` rejects out-of-bounds annotations, so shrinking the crop makes annotations disappear from render/export while remaining in history.
- **Impact:** annotations no longer align with the desktop content after moving a top/left resize handle, and out-of-bounds annotations vanish unexpectedly while undo history still contains them.
- **Action:** define and test an explicit resize policy: translate annotations by `(old_rect.x - new_rect.x, old_rect.y - new_rect.y)` and clamp or prompt discard when any annotation becomes out of bounds.

**H7 — WinRT OCR missing apartment initialization and image-dimension handling (confirmed; runtime not reproduced)**
- **Evidence:** `windows.rs:582-628` calls `OcrEngine::TryCreateFromUserProfileLanguages()`, `SoftwareBitmap::CreateCopyFromBuffer`, and `RecognizeAsync().join()` on a fresh worker thread (`main.rs:3608`) with no `RoInitialize`/`RoUninitialize` in `recognize_text` (the only `RoInitialize` in the codebase is `windows_notifications.rs:56`). Width/height use unchecked `frame.width() as i32`/`height as i32` (`602-603`). There is no check of `OcrEngine::MaxImageDimension()` and no explicit `bitmap.Close()`.
- **Impact:** OCR can fail with `CO_E_NOTINITIALIZED` depending on process apartment state, and `E_INVALIDARG`/engine failures on full-width 4K or ultrawide crops exceeding the OCR max dimension (typically 2600 px).
- **Action:** wrap `recognize_text` in an RAII `RoInitialize(RO_INIT_MULTITHREADED)` scope (dropping WinRT objects before `RoUninitialize()`), downscale crops above `OcrEngine::MaxImageDimension()`, use `i32::try_from`, and close the bitmap.

**H8 — Folder/Save dialogs rely on legacy `SHBrowseForFolderW`/`GetSaveFileNameW`, STA COM, 64 KB stack buffer, and `MAX_PATH` (confirmed)**
- **Evidence:** `windows.rs:360-438` uses `SHBrowseForFolderW` with `BIF_NEWDIALOGSTYLE` (`412`), a `[0u16; 32_768]` display-name buffer on the stack (`407`), and a `[0u16; 260]` output path buffer (`425`), silently truncating or failing on paths > 259 chars; `initial_directory` is converted with `.to_str()` (`313, 405`), dropping non-UTF-8 paths. The process disables Winit's OLE/drag-drop initialization at `main.rs:2409` (`.with_drag_and_drop(false)`), and no `CoInitializeEx(COINIT_APARTMENTTHREADED)` guard exists in `windows.rs`. Save As (`286-358`) also uses `GetSaveFileNameW` and resolves the owner by window title.
- **Impact:** the folder picker can malfunction before any capture on threads without STA COM; long/Unicode paths are unreachable; dialogs are unthemed/lack modern shell features.
- **Action:** migrate to `IFileOpenDialog` with `FOS_PICKFOLDERS` and `IFileSaveDialog` behind an STA COM RAII guard, pass `OsStrExt::encode_wide()` paths, and pass the actual Slint window HWND as owner.

**H9 — Hotkey configuration has a default-shortcut self-conflict, Caps Lock rejection, and unconditional `Alt+Backtick` hijacking (confirmed)**
- **Evidence:**
  1. `HotkeyConfig::DEFAULT` is `Ctrl+Shift+S` with `virtual_key = 'S'`; startup runs `normalize_legacy_letter()` (`main.rs:2447`) which moves ASCII letters to lowercase `key_character = 's'` (115) and sets `virtual_key = 0` (`hotkey.rs:54-62`). Recording `Ctrl+Shift+S` in Settings yields `key_character = 'S'` (83) because `from_recorded_key` does not lowercase (`hotkey.rs:64-95`). `change_shortcut` sees `requested != current` and calls `TrayService::replace_hotkey` (`tray.rs:171-212`); after layout resolution `key_character` remains 83 vs stored 115, so `requested == self.hotkey` at `tray.rs:383` is false, and `RegisterHotKey` is called for the same combo while the old one is still registered (`393-403`) → `ERROR_HOTKEY_ALREADY_REGISTERED` (1409) reported as "already registered by another application".
  2. Recording `Ctrl+S` with Caps Lock on produces `'S'`; `VkKeyScanExW` requires Shift for uppercase and `resolve_hotkey_for_foreground_layout` rejects required modifiers not in the shortcut (`windows.rs:94-113`).
  3. `refresh_alt_backtick_hotkey` (`tray.rs:273-330`) registers `Alt+<backtick key>` globally and refreshes it on a 500 ms timer/window-language change. On Turkish-Q, `VkKeyScanExW('`')` maps to the comma key (`VK_OEM_COMMA 0xBC`, explicitly asserted in `tray.rs:1036-1041`), so Carambola globally captures `Alt+,` from every application.
  4. `HotkeyConfig::validate` permits both `key_character != 0` and `virtual_key != 0` and `is_supported_virtual_key` accepts mouse-button VKs `0x01..=0x07` (`hotkey.rs:29-50, 130-137`).
- **Impact:** users cannot re-record the default shortcut, Caps Lock users get false conflicts, Turkish-Q users lose `Alt+,` system-wide and may conflict with their own chosen shortcut.
- **Action:** normalize ASCII letters in `from_recorded_key`; compare resolved `(modifiers, virtual_key)` ignoring character case; reject mouse VKs and dual key fields in `validate`; make `Alt+Backtick` opt-in or unregister it when the configured shortcut conflicts.

**H10 — Potential AB-BA deadlock between tray thread diagnostics and UI thread `SendMessageW`/join when window diagnostics are enabled (confirmed code path; deadlock not reproduced)**
- **Evidence:** `show_tray_menu` on the tray thread calls `trace_native_operation` before/after `SetForegroundWindow` and `TrackPopupMenu` (`tray.rs:944, 981, 986, 1003`). `trace_native_operation` calls `describe_window`, `trace_process_windows`, and `trace_taskbar_windows` (`window_diagnostics.rs:301-318, 469, 700`), which enumerate process HWNDs and call `GetWindowTextW` (`window_diagnostics.rs:959-964`); `GetWindowTextW` sends `WM_GETTEXT` synchronously to windows owned by the UI thread. Meanwhile the UI thread synchronously blocks on the tray thread in `TrayService::replace_hotkey` via `SendMessageW(TRAY_UPDATE_HOTKEY_MESSAGE)` (`tray.rs:183-192`) and in `Drop` via `worker.join()` (`tray.rs:230-234`). The diagnostics module itself documents that a full process snapshot can synchronously query the UI thread and deadlock on the tray worker (`window_diagnostics.rs:334-335`, providing `trace_native_event_brief` for that reason), yet `show_tray_menu` still calls the full `trace_native_operation`.
- **Impact:** with `CARAMBOLA_WINDOW_DIAGNOSTICS=1` or the `window-diagnostics` feature, opening/closing the tray menu concurrently with a hotkey change or shutdown can hang the process.
- **Action:** use `trace_native_window_brief`/`trace_native_event_brief` on the tray thread and replace cross-thread `GetWindowTextW` with `SendMessageTimeoutW(..., SMTO_ABORTIFHUNG, …)`.

**H11 — Own windows are located by `FindWindowW(None, title)` (confirmed)**
- **Evidence:** `find_app_window` (`windows.rs:268-284`) uses `FindWindowW(None, title)` and a PID check; it is used for Save As (`299`), folder picker (`398`), and overlay activation (`1006-1033`, title `"Carambola screenshot selection"`). Settings already uses `raw_window_handle` correctly (`windows.rs:115+`, `settings_hwnd`).
- **Impact:** any higher-Z-order window from another process with the same title makes `FindWindowW` return the foreign HWND, causing activation, dialog ownership, and focus operations to fail (or surfaces a spoofable target); a title-based check is fragile for a tray app whose overlay is hidden most of the time.
- **Action:** delete `find_app_window` and pass the target `slint::Window` so the exact HWND is extracted through `raw_window_handle` for overlay and dialog ownership.

**H12 — Foreground activation fragility and duplicated event-loop hop (confirmed)**
- **Evidence:** `TrayState::dispatch` already marshals to the Slint event loop via `slint::invoke_from_event_loop` (`tray.rs:339`); `main.rs:3830` wraps the same callback in a second `invoke_from_event_loop`. No `AllowSetForegroundWindow` call exists in `src/`. `activate_overlay` discards the `SetForegroundWindow` result (`windows.rs:1026-1030`), and `activate_settings_window` returns an error if `SetForegroundWindow` fails (`windows.rs:262-264`).
- **Impact:** capture triggered from a hotkey/tray while another app is active can open without keyboard focus, sending Escape/Ctrl+C/Ctrl+S to the underlying application; opening Settings can show a foreground error banner depending on Windows foreground-lock rules. The extra hop adds unnecessary latency.
- **Action:** remove the duplicate `invoke_from_event_loop`, call `AllowSetForegroundWindow(std::process::id())` on the tray thread before dispatching (or use the hotkey invocation context), and check/log `SetForegroundWindow` failures.

**H13 — Start Menu toast shortcut uses `IShellLinkW` from an MTA thread and rewrites the `.lnk` on every export without synchronization (confirmed code; runtime failure not reproduced)**
- **Evidence:** `show_screenshot_notification_inner` creates `ComApartment` with `RO_INIT_MULTITHREADED` (`windows_notifications.rs:87`) and calls `ensure_start_menu_shortcut()` (`89`), which `CoCreateInstance`s `ShellLink` (`203-205`), loads an existing `.lnk` with `STGM_READWRITE` (`207-209`), updates it, and calls `persist.Save(...)` (`239`). `%APPDATA%` is hardcoded (`185-191`) instead of resolving `FOLDERID_Programs`; there is no lock/`OnceLock` guarding concurrent exports, and the entire operation repeats on every Copy/Save/OCR notification.
- **Impact:** rapid back-to-back exports can race on the `.lnk` file (`STG_E_SHAREVIOLATION`), causing notification failures; redirected Start Menu folders are missed; `CLSID_ShellLink` is an apartment-threaded shell object created in an MTA thread (behaviour depends on Windows COM marshaling and is not verified at runtime).
- **Action:** create the shortcut once per process under a mutex/`OnceLock`, only rewrite when target/AUMID differ, resolve `FOLDERID_Programs` with `SHGetKnownFolderPath`, and perform the shell-link work on an STA thread (or register the AUMID under `HKCU\Software\Classes\AppUserModelId`).

**H14 — CI lacks warning-failing, feature coverage, supply-chain checks, and the website deployment workflow is deleted in the working tree (confirmed)**
- **Evidence:**
  - `windows-native-tests.yml:27-39`: runs `Test-ReleaseMetadata.ps1`, `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets` (**no `-D warnings`**), `cargo check --locked`, `cargo test --locked` (omits `--all-targets`). It has no Cargo cache, no `--features window-diagnostics` check/build, no `cargo audit`/`cargo deny`, and no website check. Local clippy emits **34 bin warnings + 40 test warnings** and still exits 0, so CI silently accepts them.
  - Both workflows use mutable action tags (`actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `actions/setup-node@v4`) rather than commit SHAs.
  - `.github/workflows/deploy-website.yml` is deleted (unstaged) in the working tree while `PROJECT_STRUCTURE.md:9` and `README.md:106-107` still document it; committing the tree without recovering it removes GitHub Pages deployment.
- **Impact:** warnings/dead code regress unnoticed; the optional diagnostics feature can break without CI noticing; mutable action tags are a supply-chain risk for a release workflow with `contents: write`; website deployment stops.
- **Action:** clean warnings and add `-- -D warnings`, run `--all-targets` and `--features window-diagnostics`, cache Cargo, pin Actions to SHAs, add `cargo audit`/`cargo deny` and a website `npm ci && npm run build` check, and explicitly restore or intentionally remove `deploy-website.yml` with docs updated.

### 4.3 Medium

| ID | Finding | Evidence | Impact / note |
|---|---|---|---|
| M1 | `translate_clamped` teleports near-edge text and traps oversized text at `x = 0` | `annotations.rs:387-403`; upper bound is `(max_x - rendered.width).max(0.0)` regardless of the text's previous overhang; validation allows `position.x <= width` (`annotations.rs:530-545`) | Dragging text 1px vertically near the right edge can jump it far left; text wider than a narrow crop snaps to 0 and cannot be moved horizontally. Confirmed math. |
| M2 | Draft previews use stale `order = document.len()` instead of monotonic `next_order` | `annotations.rs:1576-1600` vs `next_order` assignment in `add` (`738, 776-793`) | After undo/delete, a new draft can render **under** a higher-order Mosaic during drawing, then pop above on release. Confirmed. |
| M3 | Single click in Mosaic tool returns `Err` because `finish` matches exact error strings and omits the mosaic error | `annotations.rs:1558-1574` vs mosaic validation message at `560` | Zero-size mosaic click logs "Could not finish annotation: mosaic bounds…" instead of being a silent no-op. Confirmed. |
| M4 | Hover cursor and click behavior disagree near selection resize handles | `interaction.rs:253-267` (`should_show_movable_cursor` ignores `selection_hit`) vs `219-234` (`resolve_pointer_down` checks `SelectionHit::Resize` before `hit_text_id`) | Shows Move cursor over saved text near a crop edge, but click resizes the crop instead of moving/editing the text. Confirmed by precedence order. |
| M5 | "Text position updated." status is wiped immediately by `show_text_editor` | `main.rs:1711-1712` calls `set_text_entry_message` then `show_text_editor`, which resets `text_entry_message` to `""` at `654` | User never sees confirmation of reposition; open color/size popups also remain open on canvas click. Confirmed. |
| M6 | `ViewportToFrame::validate(1.0)` uses a fixed 1.0 **physical** pixel tolerance | `geometry.rs:73-88` (`transform_for` calls `validate(1.0)`), `132-150`, `159-166` | At 175% (`1102×…`), 225%, 250% DPI, 1-logical-pixel viewport rounding gives 1.75–2.5 physical px error > 1.0, potentially rejecting every pointer event. Confirmed arithmetic. |
| M7 | `CaptureSession` has no generation/token | `session.rs:48-56` (`finish()` unconditionally stores `IDLE`) | A stale capture worker from session #1 finishing after session #2 starts can reset session #2 to idle, allowing overlapping captures. Confirmed race in code. |
| M8 | `ensure_png_extension` rejects valid dotted names and accepts empty paths | `export.rs:27-36` | `report.v1.2` is rejected as non-PNG; `PathBuf::from("")` returns `Ok("")`. Confirmed by logic. |
| M9 | Notification preview lifetime/IO hazards | `notification_preview.rs:17-21` (clones full RGBA buffer for thumbnail), `58-93` (`sync_all` on disposable temp file; `fs::remove_file` while `file` handle still in scope on write error), `107-129` (URI builder corrupts UNC/`\\?\` paths); temp previews are only removed by `Drop` | Full 4K clone per notification; write-error cleanup may fail on Windows open handle; UNC/`\\?\` preview URIs malformed; crash/force-exit orphanes screenshot thumbnails under `%TEMP%\Carambola\ToastPreviews`. Confirmed code. |
| M10 | Settings persistence edge cases | `settings.rs:29-42` (`exists()` then `read_to_string()` TOCTOU), `57-63` (empty `APPDATA=""` yields relative path), `85-111` (`validate_save_directory` only calls `read_dir`, accepting read-only dirs; `%USERPROFILE%\Pictures` ignores Known Folder redirection such as OneDrive) | Settings can silently point at CWD or fail late on read-only/redirected folders. Confirmed code. |
| M11 | `begin_move_annotation` does not clear `text_draft` | `annotations.rs:1355-1376` sets `self.draft = None` only; compare `begin_text_edit`/`begin`/`undo` which clear both | If a text draft and move draft were simultaneously active, `annotations_for_render` would render both; state-invariant inconsistency. Confirmed. |
| M12 | Windows desktop integration bundle | `windows.rs:460-490` no `OpenClipboard` retry; `windows.rs:13-38` `ERROR_ACCESS_DENIED` from named mutex becomes fatal error; `assets/carambola.rc:1-27`/`build.rs` embed no `RT_MANIFEST` (no `supportedOS`, ComCtl32 v6, or PMv2 manifest) and `windows.rs:713-718` returns fatal `Err` if `SetProcessDpiAwarenessContext` fails (e.g., compatibility override); `main.rs:2782-2846` pre-positions hidden HWND and uses `Fullscreen(None)` heuristic; `windows.rs:1000-1004` `DwmFlush` failure aborts capture; `tray.rs:326-329` 500ms idle timer; `tray.rs:221-235` `Drop` join can hang if modal menu is open | Reliability issues under clipboard contention (Win+V/RDP), elevated-instance coexistence, compatibility-layer DPI overrides, RDP/virtual display `DwmFlush` failure, adjacent mixed-DPI monitors. Confirmed code; some scenarios inferred. |
| M13 | Full-crop software re-rasterization on the UI thread on every pointer move | `main.rs:1868-1881, 1941-1954, 1985-1991` call `refresh_annotation_preview`; `2329-2358` renders composite + copies into `SharedPixelBuffer`/Slint `Image` synchronously; `annotation_render.rs:169` clones the entire source RGBA buffer (`source.pixels().to_vec()`); `line()`/`stamp()` (`358-372`) stamp discs along the stroke with overdraw | 4K crops (33 MB RGBA) are cloned/re-rendered on every move; scales poorly with resolution and annotation count; software renderer selected (`main.rs:2407`). Confirmed code; frame-time impact not profiled. |
| M14 | Experimental macOS adapter has AppleScript escaping gap and unimplemented capture | `macos.rs:9-14` capture returns "not implemented yet"; `macos.rs:1` says later Phase B; `escape_applescript_string` (`40-42`) escapes only backslash and double quote, not `\r`/`\n`, while the path is interpolated into a multi-line `osascript -e` script (`64-99`) | A folder name containing newline can break out of the intended `POSIX file` literal and inject AppleScript lines. Low exposure today (non-release target), but should be fixed before any macOS work. Confirmed. |
| M15 | Dependency/build bloat and undocumented vendored Winit patch | `Cargo.toml:20` `renderer-femtovg` enabled although Windows selects `software` (`main.rs:2407`); `Cargo.toml:24` `slint` `system-tray` feature unused (custom Win32 tray); `objc2`/`objc2-app-kit` (`69-70`) have no references in `src/`; `cc`/`embed-resource` unconditional build deps; no `[profile.release]`; `vendor/winit-0.30.13/src/platform_impl/windows/window.rs:805-807` has the patched `GetWindowPlacement` block with return value ignored and no patch note | Slower builds, larger binary/attack surface, upgrade friction for Slint/Winit. Confirmed by grep; prior estimates of binary size were not re-measured. |
| M16 | Documentation and website drift from actual behavior | `website/src/App.tsx:25` says "eight annotation colors" while `overlay.slint:560` has 5; `App.tsx:28` says "Capture Screen" while `tray.rs:952` says "New Screenshot"; `WINDOWS_MANUAL_REGRESSION.md:3,10,27` says "Phase 8.4", "primary monitor", "Done"; `PROJECT_STRUCTURE.md:9` lists deleted `deploy-website.yml`; no docs describe the new 4-tier mouse model / `interaction.rs`; `README.md` entirely describes the v1.1.1 branch (no installer/updater) which is correct for `dev` but diverges from `master` | User-facing copy is inaccurate; manual QA checklist misses the exact new gestures under development and still asks to verify obsolete behavior. Confirmed. |
| M17 | `main.rs` monolith and fragmented shared state | `main.rs` is 4,187 lines; `SelectionState` (`535-551`) has 14 `Arc<Mutex<…>>` + atomics; 104 `.lock().expect(...)` calls in `main.rs`; state reset duplicated in `schedule_capture_close` (`155-164`), `reset_to_new_selection` (`1109-1147`), `on_request_capture` (`2651-2660`), cancel fallback (`2928-2958`), and `finish_selection_gesture` (`1470-1482`); Slint layout constants duplicated in Rust (`TOOLBAR_DESIGN_WIDTH` etc.) and `overlay.slint`; clippy reports `usage of an Arc` that is not `Send`/`Sync` on the tray service slot (`2547`) | Any panic while holding a lock poisons the app (`.expect` panics thereafter); resets are easy to drift (e.g., M5); every UI change touches multiple synchronized places. Confirmed. |
| M18 | Working-tree documentation inconsistency around `TODO.md` and prior audit | `HEAD:TODO.md` contains an unresolved user report ("notification banner not appearing"); `IMPLEMENTATION_PLAN.md:19-21` says `TODO.md` preserves it; working-tree `TODO.md` is empty; untracked `PROJECT_AUDIT_REPORT.md` (2026-12-11) is present but not committed | The open notification issue may be accidentally dropped if the empty file is committed; an unversioned 598-line audit document can be mistaken for repository documentation. Confirmed snapshot state. |

### 4.4 Low / Informational

| ID | Finding | Evidence |
|---|---|---|
| L1 | Overlay shortcuts ignore Alt/AltGr modifiers | `lifecycle.rs:43-58` checks only `control`/`shift`/`text_editor_active`; `AltGr` reports Ctrl+Alt on many layouts, so `Ctrl+Alt+S`/`Ctrl+Alt+C` outside text editing are treated as Save/Copy when the OS delivers those flags (tests cover only Ctrl/Shift). Confirmed signature; runtime key mapping inferred. |
| L2 | Environment variable read on every mouse move | `windows.rs:640` (`CARAMBOLA_CURSOR_DIAGNOSTICS` via `std::env::var_os`) is called from `diagnose_cursor_motion`, invoked for every `pointer-move` (`main.rs:2984`). Confirmed performance nit. |
| L3 | OCR completion type derives `Debug` with raw recognized text | `ocr.rs:8` (`#[derive(Debug, …)] pub enum OcrCompletion { Copied { text: String }, … }`). Current code does not log the field, but future debug logging could leak screen text/PII. Confirmed definition. |
| L4 | PNG encoding uses default compression and no explicit filter | `export.rs:9-16` (`PngEncoder::new`). 4K save latency could be reduced with fast compression/filter selection; no benchmark exists. Confirmed code. |
| L5 | Atomic write has no Windows rename retry and temp files are not hidden | `atomic_file.rs:45-49` calls `fs::rename` once and returns errors (Defender/OneDrive transient sharing locks); temp names `.carambola-save-…tmp` have no hidden attribute. Confirmed. |
| L6 | No `.gitattributes`; Git reports LF→CRLF conversion warnings for edited Rust files | `Test-Path .gitattributes` false; `git diff` warning lines during inspection. Contributes to noisy diffs. Confirmed. |
| L7 | Workspace contains large ignored leftovers outside the repo | `src-tauri/target-*` directories exist with no tracked Tauri source/manifest; root `node_modules/`, `dist/`, `release-artifacts/` (local v1.0–v1.2 packages) are ignored. Not part of deliverables but wastes disk and confuses audits. Confirmed directory listing; sizes not re-measured in this pass. |
| L8 | No crash handler/crash reporter | `rg "set_hook|panic::|catch_unwind|backtrace" native-app/src` returns no matches; logging is `env_logger` to stderr plus opt-in diagnostics log at `%LOCALAPPDATA%\Carambola\diagnostics\window-lifecycle.log` (`window_diagnostics.rs:382-414`). Confirmed absence in source. |

---

## 5. Tests, CI & Build Status

### 5.1 Checks actually executed by this audit

All commands were run from `E:\Projects\carambola` unless noted.

| Check | Command | Result |
|---|---|---|
| Rust formatting | `cargo fmt --all -- --check` (in `native-app/`) | **Passed** — exit 0, no output |
| Rust tests | `cargo test --locked --all-targets` (in `native-app/`) | **Passed** — `146 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s` (Windows MSVC host; includes Win32 monitor enumeration, instance-lock, tray icon, and notification helper tests) |
| Clippy | `cargo clippy --locked --all-targets` (in `native-app/`) | **Exit 0 with warnings** — `carambola-native` bin: 34 warnings (4 duplicates); test target: 40 warnings (18 duplicates); vendored `winit` build script: 1 warning. Notable categories: `chunks_exact` constant size (12), field assignment outside initializer (5), useless `vec!` (5), `chunks_exact_mut` constant size (4), unused methods/functions (dead code), `Arc` not `Send`/`Sync`, `SHBrowseForFolderW` mutable reference |
| Release metadata script | `./tools/Test-ReleaseMetadata.ps1` (in `native-app/`) | **Passed** — output: `Release metadata validation tests passed.` |
| Website type-check | `npx tsc --noEmit` (in `website/`) | **Passed** — exit 0, no diagnostics |
| Remote refs | `git ls-remote --heads origin` | **Succeeded** — remote `dev` = `cfd8a4c…`, remote `master` = `89b7722…`; current branch absent from remote |
| GitHub CLI availability | `Get-Command gh` | **Not installed** — GitHub Actions runs and GitHub Releases API could not be queried |

**Not executed:** `cargo build --locked --release`, `cargo check --locked` separately (clippy performs compilation; `cargo check` was not run standalone), running the GUI application, physical Windows manual regression, `npm run build` / `vite build` for the website, any installer/updater build, or any GitHub Actions workflow. Therefore project documentation claims about release artifacts, signing, workflows, and installer behavior are **not validated by execution** in this report.

### 5.2 Existing automated tests

`cargo test` reports 146 tests. Distribution of `#[test]` markers in source (from `rg`):

| Area | Files | Test functions |
|---|---|---|
| Annotations | `core/annotations.rs` | 27 |
| Annotation rendering/text | `core/annotation_render.rs` | 17 |
| Toolbar layout + Slint source assertions | `main.rs` | 15 |
| Selection gesture math | `core/selection.rs` | 14 |
| New pointer interaction model | `core/interaction.rs` (untracked) | 9 |
| Frame/display/geometry | `core/frame.rs` (8), `core/display.rs` (6), `core/geometry.rs` (6) | 20 |
| Export/atomic/clipboard/notification preview | `export.rs` (7), `atomic_file.rs` (3), `clipboard.rs` (2), `notification_preview.rs` (4) | 16 |
| Settings/hotkey/lifecycle/session/OCR | `settings.rs` (7), `hotkey.rs` (7), `lifecycle.rs` (7), `session.rs` (5), `ocr.rs` (6) | 32 |
| Cross-module workflow | `core/workflow_test.rs` | 4 |
| Windows platform helpers | `tray.rs` (4), `windows.rs` (4), `windows_notifications.rs` (3), `taskbar.rs` (2) | 13 |

(Counts include test modules with multiple functions; `cargo` is the authoritative total of 146.)

**Test quality assessment**

- **Strength:** core tests are real behavioral tests. They assert pixel output, crop/desktop origin math, DPI round-trips at 100/125/150%, undo/redo ordering, move clamping, annotation history, icon decoding, mutex instance-lock semantics, release metadata validation, and XML escaping. The new `interaction.rs` and `workflow_test.rs` tests exercise the documented four-tier precedence and middle-mouse crop move math. All 146 tests ran on this Windows machine and passed.
- **Weakness:** `main.rs:4164-4181` (`overlay_slint_uses_default_size_1_and_compact_icon_only_text_editor_buttons`) only checks substrings of `include_str!("../ui/overlay.slint")`; it asserts the **36px** height string and icon paths, giving false confidence about real rendered Fluent `TextEdit` geometry and focus behavior. There are no headless Slint UI tests on this branch (`i-slint-backend-testing` exists only as a dev-dependency on `master`), no test that dispatches Slint pointer/key events through `OverlayPrototype`, and no test covering the new hover-cursor/selection-handle precedence or text drag-vs-edit through the real UI.
- **Untested or under-tested areas:** crop resize with existing annotations (H6); text near right/bottom edge and oversized text (M1); draft z-order after undo (M2); single-click mosaic (M3); color/size focus retention (H5); hotkey re-record case/Caps Lock/Alt+Backtick conflicts (H9); OCR WinRT apartment/dimension limits (H7); clipboard retry and non-DIBV5 consumers; toast lifecycle/delivery and the open notification-banner report; real tray menu re-entrancy; multi-monitor physical layouts and fractional DPI 175–300% (M6); `CaptureSession` stale-worker race (M7); notification preview UNC/extended paths and write-error cleanup (M9); settings TOCTOU/empty APPDATA (M10); website production build; release workflow execution.

### 5.3 Manual regression documentation

`native-app/WINDOWS_MANUAL_REGRESSION.md` exists and covers display capture/geometry, lifecycle, and overlay taskbar regression. It is **stale and incomplete** for this branch:

- Header says checks are pending on the "current Phase 8.4 build" (`:3`).
- Says "Confirm capture targets the primary monitor" (`:10`) although code captures the display under the cursor (`main.rs:2693`, `windows.rs:847`).
- Refers to finishing "with Done" (`:27`); no Done button exists in the current toolbar.
- Has no checks for middle-mouse selection move, `Ctrl+Left` annotation move, Text click-vs-drag threshold, hover cursor, compact text editor/resize, Turkish IME typing, undo/redo move, OCR, notifications, or Settings.
- All checkboxes are unchecked, so manual verification is still pending.

### 5.4 CI/CD workflows and build configuration

- **`windows-native-tests.yml`** (39 lines): triggers on push to any branch and PRs touching `native-app/**` or either workflow file; least-privilege `contents: read`; runs release metadata test, fmt, clippy (without `-D warnings`), `cargo check`, `cargo test --locked`. No cache, no `--all-targets` on test, no `--features window-diagnostics`, no `cargo audit`/`cargo deny`, no website build, actions pinned by tag. It does not trigger on root docs/website changes.
- **`release-native.yml`** (149 lines): tag trigger `v*.*.*`, `contents: write`, builds on `windows-latest`, validates tag vs Cargo version via `tools/Validate-ReleaseMetadata.ps1`, verifies tag is on `origin/master`, runs checks/tests, builds `--release`, stages standalone EXE + portable ZIP + `SHA256SUMS.txt`, creates draft release, re-downloads assets and compares SHA-256, verifies draft asset names, then publishes. It is **broken in three places** on this branch (C5) and does not build an installer, sign binaries, or generate SBOM/provenance.
- **`deploy-website.yml`** (in HEAD; deleted in working tree): GitHub Pages build (`npm ci`, `npm run build` in `website/`) and deploy jobs on pushes to `master` touching `website/**` or the workflow. Deleting it disables website deployment.
- **Windows build configuration:** `native-app/build.rs` compiles `ui/overlay.slint` with `slint_build`, generates a `.rc` with icon/version from `CARGO_PKG_VERSION`, embeds resource via `embed-resource` (with `.manifest_required()`, but `assets/carambola.rc` contains only `ICON` + `VERSIONINFO`, no `RT_MANIFEST`); compiles macOS Vision bridge with `cc` only on macOS. Cargo `[patch.crates-io]` points `winit` at `vendor/winit-0.30.13`; no `[profile.release]` tuning. No installer/packaging scripts exist on this branch (they exist only on `master`).
- **Local packaging metadata tests:** `native-app/tools/Test-ReleaseMetadata.ps1`, `Validate-ReleaseMetadata.ps1`, `ReleaseMetadata.psm1` validate tag/version consistency and draft/workflow assumptions. They passed locally.

---

## 6. Release & Distribution Readiness

### 6.1 Confirmed facts (current branch vs `master`)

| Capability | Current branch (`feat/annotation-ux-mouse-interactions` = `dev`, `v1.1.1` in Cargo) | `master` / `origin/master` (`89b7722`, tag `v1.2`, Cargo `1.2.0`) |
|---|---|---|
| Release target | Windows 10/11 x64 (README, docs) | Same README claim |
| Binary/package name | `carambola-native` (`carambola-native.exe`) | `carambola` (`Carambola.exe`) per `master:native-app/Cargo.toml` |
| Portable distribution | Standalone EXE, portable ZIP with `README.txt`, `SHA256SUMS.txt` (workflow `release-native.yml:68-102`) | Similar artifacts plus installer |
| Installer | **None** on branch (`dev` file list); README says no installer/uninstaller | **Present**: `installer/windows/carambola.iss`, `scripts/build-windows-installer.ps1`, Inno Setup 7.1.1 pin/verification in `master:.github/workflows/release-native.yml`; per-user install and install/uninstall validation steps in workflow |
| Auto-updater | **None** on branch | **Present on master**: `native-app/src/core/updater.rs`, `native-app/src/platform/windows_updater.rs`, `semver` dep, `windows_startup.rs`; not deep-audited here |
| Startup registration | **None** on branch | `native-app/src/platform/windows_startup.rs` on master |
| Versioning | `native-app/Cargo.toml` = `1.1.1`; `build.rs` generates Windows version resource from it; tag validator enforces `vMAJOR.MINOR.PATCH` on this branch | `1.2.0` in master Cargo.toml; tag `v1.2` is two-part; master metadata validator/workflow expects `MAJOR.MINOR` (workflow comment `master:.github/workflows/release-native.yml:6`); tag naming is inconsistent across history |
| Existing tags | Latest reachable tags on `dev` lineage: none of the release tags (`v1.0.0` is the closest ancestor tag; `git describe` = `v1.0.0-25-gcfd8a4c`); **no `v1.1.1` tag exists** | Latest tag `v1.2` at `89b7722` (2026-11-11) |
| Release automation | Tag workflow exists but fails deterministically (C5); no `workflow_dispatch`; no installer step | Rewritten 300+ line workflow with `workflow_dispatch`, draft resume, step-level target dir, pinned/verified Inno Setup, upload verification, installer validation, and publish |
| Authenticode signing | **None** for app or ZIP; README states Windows may show publisher warning | **None** for Carambola EXE/installer (master README says unsigned); workflow validates only the Inno Setup tool's own signature |
| Update trust model | Not applicable | Updater/installer not verified in depth; note both download and `SHA256SUMS.txt` come from the same unsigned GitHub release, so checksum verification protects against transit corruption, not a compromised release/account (inference from architecture; not tested) |
| License compliance | **Blocked** (C4): no LICENSE, Slint 1.18.1 triple license, no attribution | Same Slint dependency; root has no LICENSE (file list diff shows none added); not fixed on master |
| Crash handling | No panic hook/crash reporter (L8); env_logger stderr; opt-in diagnostics log under `%LOCALAPPDATA%\Carambola\diagnostics\` | Not checked separately |
| Logging/privacy | README documents local-only processing, temp toast PNGs, opt-in diagnostics capturing titles/paths/handles; diagnostics off unless feature/env enabled; OCR text not logged today (only generic messages) | Same branch files; master additionally has updater network access (HTTPS to GitHub), not audited here |
| Known release blockers | C1–C5; H1–H14; no v1.1.1 tag; broken release workflow; stale docs/manual checklist; physical QA pending | Slint license (shared), shared tray/GDI/annotation/OCR code issues, unsigned outputs, updater hardening/Temp cleanup not audited, tag-format inconsistency |

### 6.2 Confirmed facts vs recommendations

**Confirmed facts**

- The current branch is a portable-only, unsigned, license-non-compliant v1.1.1 code line with all new UX work uncommitted, 12 commits behind `master`, and a release workflow that cannot publish a tagged build as written.
- There is no installer, no updater, no startup registration, and no code-signing setup on the current branch; those v1.2 capabilities exist only on `master` and cannot be assumed for this branch.
- A local, git-ignored `release-artifacts/` directory contains files for `v1.0`, `v1.1.1`, `v1.2` (including `Carambola-Setup-1.0.exe`), but these are ignored workspace artifacts, not proof of published releases or current-branch artifacts. GitHub Releases state could not be queried (`gh` missing).
- The website type-checks (`npx tsc --noEmit`) but contains inaccurate feature copy and its deployment workflow is deleted in the working tree.
- All manual regression checks remain unchecked; no physical desktop validation was performed in this audit.

**Recommendations**

- Treat C1–C5 and H1–H2 as release-blocking. Do not publish binaries or tag a release from the current working tree.
- Reconcile `dev` with `master` and move the feature work onto the reconciled base before any release; then re-verify `master`-only installer/updater/startup behavior rather than assuming it is unaffected.
- Resolve Slint licensing before any public binary distribution; the absence of a project license does not remove dependency obligations.
- Add Authenticode signing (and verify signer in the updater on master) before public promotion; do not describe checksums as a substitute for signing.
- Add crash reporting or at least a panic hook that writes a diagnostic breadcrumb without screen content, and clean up `%TEMP%\Carambola\ToastPreviews` on startup and uninstall.
- Establish a release checklist that includes: version/tag match, workflow dry run via `workflow_dispatch` (once merged), installer install/upgrade/uninstall test, multi-monitor DPI manual matrix, OCR language-pack matrix, toast verification, and clean `cargo clippy -- -D warnings`.

---

## 7. Overall Project Assessment

### 7.1 Development maturity

Carambola is a **late-prototype / early-beta native Windows application** on the current branch. The domain layer (`native-app/src/core/`) is thoughtfully decomposed and unusually well tested for a small project: 146 fast deterministic tests pass, covering geometry, selection math, annotations, undo/redo, export/atomic writes, settings, OCR policy, and DPI fixtures. The Windows capture, clipboard memory ownership, tray threading, and DPI synchronization code show real engineering effort and root-cause work (including a vendored Winit fix).

At the same time, the current branch is **not in a releasable state**: the newest UX feature exists only as uncommitted edits on a branch that is 12 commits behind `master`, and several production-quality gaps remain in the exact areas that matter for a screenshot tool (text rendering correctness/performance, focus handling in the text editor, tray lifetime safety, WinRT lifetimes, OCR initialization, hotkey edge cases, release workflow correctness, and licensing).

### 7.2 Most successfully implemented areas

1. **`core/` domain model and tests** — selection geometry, coordinate contracts, annotation document/history, software rasterizer structure, atomic file write, clipboard DIB builder, OCR result policy, release metadata validation. Most of these have meaningful assertions rather than smoke tests.
2. **Capture and geometry pipeline** — physical-pixel frame abstraction, cursor-monitor selection, display metadata validation across capture/overlay transitions, and DPI-change re-projection with workflow tests at 100/125/150%.
3. **Image safety basics** — checked pixel arithmetic (`frame.rs`, `clipboard.rs`, `annotation_render.rs`), immutable `CapturedFrame`, RAII `HGLOBAL` ownership after successful `SetClipboardData`, same-directory exclusive temp files with `sync_all` before rename.
4. **In-progress interaction model design** — extracting pointer precedence into pure `interaction.rs` with table-driven tests is the right direction and is already wired into the controller; it just needs commit/rebase, real UI tests, and bug fixes.
5. **Clear documentation of v1.1.1 scope/privacy** — `README.md`, `ARCHITECTURE.md`, `TECHNICAL_DECISIONS.md`, and `OCR.md` are candid about limitations (no installer/updater/signing on this line, local-only processing, opt-in diagnostics, experimental non-Windows adapters).

### 7.3 Main technical risks

1. **Git/release governance:** uncommitted-only feature work on a branch that has no commits and is 12 commits behind `master`; mixed-in deletion of the website workflow and emptied `TODO.md`; inconsistent tags and a broken release workflow on this base.
2. **Memory/lifetime safety in Win32/WinRT:** tray raw-pointer aliasing UB with modal menu re-entrancy (C2); WinRT MTA torn down with live `ToastNotification` objects in a static map (C3); potential diagnostics deadlock between tray and UI threads (H10).
3. **Rendering/UX correctness and performance:** missing `GdiFlush()` before reading DIB text (H2); uncached GDI object churn and full-crop DIB allocation per text annotation on every hover/drag (H3, H4); full-crop re-render on the UI thread (M13); compact text editor height regression and focus theft (H1, H5); annotations broken by crop resize (H6).
4. **Windows integration edge cases:** OCR apartment/limits (H7); legacy dialogs/MAX_PATH/STA (H8); hotkey self-conflict/Caps Lock/`Alt+,` hijack (H9); title-based `FindWindowW` (H11); foreground activation (H12); Start Menu shortcut/COM (H13).
5. **Legal/compliance:** Slint 1.18.1 license obligations unaddressed (C4) with no project `LICENSE` and public binaries already present in local artifacts.

### 7.4 Incomplete or unreliable areas

- Text editor UX (height, focus retention, drag/reposition edge cases, no headless UI tests).
- Tray menu/lifecycle, toasts, WinRT OCR, and folder/Save dialogs under real Windows interaction.
- Crop resize with existing annotations; fractional/high DPI validation; text clamping near edges; draft z-order after undo; zero-size mosaic click.
- Pipeline quality gates (Clint warnings ignored, no feature/audit checks, no action pinning).
- Installer/updater/startup/code signing are absent on this branch; website copy and manual regression checklist are stale.
- macOS/Linux adapters are explicitly incomplete (no capture path).

### 7.5 Major blockers before the next release

1. Commit and reconcile the branch with `master`; restore or intentionally remove `deploy-website.yml`; resolve `TODO.md` state (C1, M18).
2. Fix release workflow failures and make tag/version policy consistent (C5).
3. Resolve Slint licensing and add a project license (C4).
4. Fix tray UB/re-entrancy and WinRT notification lifetime (C2, C3).
5. Fix text editor height/focus (H1, H5) and the GDI correctness/performance issues (H2–H4), and add headless Slint tests.
6. Fix crop resize annotation handling, OCR initialization/limits, and hotkey defects (H6, H7, H9), or explicitly disable/document affected paths.
7. Perform the physical Windows manual regression matrix; it has not been done.

### 7.6 Suitability for public promotion

**Not suitable in its current state.** The current branch cannot be built from a commit, its feature work is uncommitted, its release workflow is broken, its binary distribution is license-non-compliant, and confirmed high-severity Windows lifetime/rendering/UX defects remain in core flows. `master` (`v1.2`) is materially closer to a distributable beta because it has the installer, updater, startup integration, fixed CI workflow, and text-typing fix, but it still shares the Slint licensing gap, the tray UB, the GDI/annotation issues, unsigned binaries, and an unverified updater; it should be hardened before public promotion as well.

### 7.7 Highest-value next steps

1. **Sync and commit** (C1) — fast-forward `dev` to `master`, move the uncommitted interaction/text-editor work onto it, commit `interaction.rs` + icons, and resolve conflicts and working-tree anomalies.
2. **Eliminate the two critical Windows lifetime bugs** (C2, C3) and add OCR apartment/limit handling (H7).
3. **Fix text editor and rendering defects** (H1, H2, H3, H4, H5) and port `master`'s headless Slint tests.
4. **Fix release workflow + licensing** (C4, C5) before producing any public binary.
5. **Harden hotkeys, dialogs, activation, diagnostics, and CI** (H8–H14), then run the updated physical Windows manual checklist.

---

## 8. Recommended Next Steps

No deadlines are implied; priorities reflect release risk and dependency order.

| Priority | Task | Reason | Relevant Files | Estimated Complexity |
|---|---|---|---|---|
| P0 | Commit the current work and reconcile `feat/annotation-ux-mouse-interactions` / `dev` with `origin/master` (`89b7722`); decide on `deploy-website.yml` deletion and `TODO.md` content | All UX work is uncommitted on a branch 12 commits behind `master`; merging as-is risks losing work or regressing v1.2 installer/updater/startup/text fixes; docs reference deleted workflow | Git branches; `native-app/src/main.rs`; `native-app/ui/overlay.slint`; `native-app/src/core/*`; `native-app/Cargo.toml`; `Cargo.lock`; `.github/workflows/deploy-website.yml`; `TODO.md` | Large (conflicts expected across controller/UI/deps) |
| P0 | Fix release workflow failure modes: move target dir to step-level env, use release-list/draft-ID lookups, support `workflow_dispatch`; align tag policy | `release-native.yml:24, 46-51, 136` prevents publishing from this base; `master` already contains a fixed workflow to reconcile | `.github/workflows/release-native.yml`, `native-app/tools/*ReleaseMetadata*` | Medium |
| P0 | Resolve Slint 1.18.1 licensing: add `LICENSE` + `Cargo.toml` license and/or required Slint attribution in UI/README/website; enforce in CI | No LICENSE, README disclaims license, website says no license, no attribution; blocks public binary distribution | root `LICENSE`, `native-app/Cargo.toml`, `README.md`, `website/src/App.tsx`, `native-app/ui/overlay.slint` (About/Settings), `docs` | Small–Medium (legal decision first) |
| P0 | Fix tray raw-pointer aliasing UB and modal menu re-entrancy; handle `WM_NCDESTROY`; guard `menu_open`; make shutdown not hang | `tray.rs:578-593, 851-1010, 221-235`; confirmed UB reachable via 500 ms timer/input-language messages during open menu | `native-app/src/platform/tray.rs` | Medium |
| P0 | Replace per-notification WinRT apartment with a long-lived MTA notification worker; drain pending notifications; sweep stale temp preview PNGs; lock/once Start Menu shortcut setup | `windows_notifications.rs:38, 52-67, 87-170, 181-246`; `main.rs:173-183`; leaks/crash risk and duplicate preview files | `native-app/src/platform/windows_notifications.rs`, `native-app/src/main.rs`, `native-app/src/core/notification_preview.rs` | Medium |
| P0 | Restore compact text editor height using master's 24px Fluent chrome model (42px minimum) and preserve focus when color/size changes; port headless Slint text tests | `overlay.slint:210-211`, `interaction.rs:39-44, 311-320`, `main.rs:3247-3294`, `main.rs:4164-4181`; master `89b7722` proves 24px chrome and viewport >=36px; `Cargo.toml` lacks `i-slint-backend-testing` | `native-app/ui/overlay.slint`, `native-app/src/core/interaction.rs`, `native-app/src/main.rs`, `native-app/Cargo.toml` (dev-deps) | Medium |
| P1 | Fix GDI text correctness/performance: add `GdiFlush()`, cache measured text bounds, allocate DIBs only for clipped text bounds, skip hover hit-testing when no move modifier and tool is not Text | `annotation_render.rs:421-520, 538-611, 670-688`, `annotations.rs:174-176, 392, 654-684`, `main.rs:713-716, 740-745`; prevents blank text and 4K/hover lag | `native-app/src/core/annotation_render.rs`, `native-app/src/core/annotations.rs`, `native-app/src/main.rs` | Medium–Large |
| P1 | Fix crop-resize vs existing annotations (translate/clamp or confirm discard) and annotation edge cases (text clamp, draft z-order, mosaic zero click, reposition message, move/text-draft invariant, hover-vs-resize priority) | H6, M1–M5, M11; user-visible corruption/vanishing and contradictory cursor behavior | `native-app/src/main.rs`, `native-app/src/core/annotations.rs`, `native-app/src/core/interaction.rs`, tests | Medium |
| P1 | Fix OCR WinRT initialization and limits (`RoInitialize` RAII, `MaxImageDimension` downscale, checked casts, close bitmap) | H7; `windows.rs:582-628`, `main.rs:3608`; OCR can fail with `CO_E_NOTINITIALIZED` or oversized crops | `native-app/src/platform/windows.rs`, `native-app/src/main.rs` | Small–Medium |
| P1 | Fix hotkeys: normalize recorded ASCII letters, compare resolved combos, reject Caps Lock/mouse VK/dual-field configs, make `Alt+Backtick` opt-in or conflict-safe | H9; `hotkey.rs:29-95, 130-137`, `tray.rs:171-212, 256-330, 374-419`, `windows.rs:46-113`; default shortcut cannot be re-recorded, Turkish-Q `Alt+,` hijacked | `native-app/src/core/hotkey.rs`, `native-app/src/platform/tray.rs`, `native-app/src/platform/windows.rs` | Medium |
| P1 | Replace title-based `FindWindowW` and legacy dialogs; add STA COM guard; migrate to `IFileOpenDialog`/`IFileSaveDialog`; pass explicit Slint HWNDs; add foreground activation handling and remove duplicate event-loop hop | H8, H11, H12; `windows.rs:268-438, 1006-1033`, `main.rs:3830`, `tray.rs:339`; reliability/spoofing/focus issues | `native-app/src/platform/windows.rs`, `native-app/src/main.rs`, `native-app/src/platform/tray.rs` | Medium–Large |
| P1 | Harden diagnostics deadlock path (`SendMessageTimeoutW`, tray brief traces) and CI gates (`-D warnings` after cleanup, `--all-targets`, `--features window-diagnostics`, Cargo cache, SHA-pinned actions, `cargo audit`/`deny`, website build) | H10, H14; `window_diagnostics.rs:301-318, 959-964`, `tray.rs:944-1003`, `.github/workflows/*`; warnings currently pass CI (34 bin/40 test), supply chain and website checks missing | `native-app/src/platform/window_diagnostics.rs`, `native-app/src/platform/tray.rs`, `.github/workflows/windows-native-tests.yml`, `.github/workflows/release-native.yml` | Medium |
| P2 | Refactor `main.rs` into focused controller/store modules; consolidate `SelectionState` into UI-thread `Rc<RefCell<…>>` with immutable snapshots for workers; remove dead code and reduce clippy warnings | M17; 4,187-line file, 14 `Arc<Mutex>` + 104 `.lock().expect`, duplicated resets and duplicated Slint/Rust layout constants; reduces poisoning/panic and regression risk | `native-app/src/main.rs` (new `app/` modules), `native-app/src/core/*`, `native-app/ui/overlay.slint` | Large |
| P2 | Improve rendering architecture/performance: separate static crop from annotation layer, dirty-region rendering, capsule-SDF/stamp optimization, add benchmarks (1080p/4K, 1080p debug/release), optimize PNG and notification thumbnail allocation | M13, L4, M9; full-crop clone/render per move and per text DIB; software renderer on UI thread | `native-app/src/core/annotation_render.rs`, `native-app/src/core/notification_preview.rs`, `native-app/src/core/export.rs`, `native-app/src/main.rs` | Large |
| P2 | Harden Windows platform edges: embedded `RT_MANIFEST` (PMv2/ComCtl/supportedOS), non-fatal DPI init where compatible, clipboard `OpenClipboard` retry + additional formats, atomic rename retry, `SingleInstanceGuard` access-denied handling, explicit monitor for fullscreen, Known Folder paths, tray timer shutdown | M12, L5, M9, M10; edge failures on locked-down/elevated/RDP/redirected-folder machines | `native-app/assets/carambola.rc`, `native-app/build.rs`, `native-app/src/platform/windows.rs`, `native-app/src/platform/tray.rs`, `native-app/src/core/settings.rs`, `native-app/src/core/atomic_file.rs` | Medium |
| P2 | Sync documentation/website with reality; update `WINDOWS_MANUAL_REGRESSION.md` for the new mouse model and pending checks; prune unused deps/features (`renderer-femtovg`, `system-tray`, `objc2*`), add `[profile.release]`, document/upstream Winit patch; add `.gitattributes` | M15, M16, L6; stale manual checklist and website claims; no docs for interaction model; build bloat | `website/src/App.tsx`, `native-app/WINDOWS_MANUAL_REGRESSION.md`, `PROJECT_STRUCTURE.md`, `README.md`, `ARCHITECTURE.md`, `native-app/Cargo.toml`, `native-app/vendor/winit-0.30.13/`, `.gitattributes` | Small–Medium |
| P2 | Execute full physical Windows QA and release dry-run on a clean tagged commit: single/multi-monitor, 100/125/150/175%+ DPI, negative origins, Turkish IME/Turkish-Q, tray menu hold/re-entrancy, toast delivery, OCR language packs, installer install/upgrade/uninstall (after merge), updater handoff | No runtime validation in this audit; `WINDOWS_MANUAL_REGRESSION.md` all unchecked; several failure scenarios are code-level inferred and need reproduction | `native-app/WINDOWS_MANUAL_REGRESSION.md`, test matrix, `.github/workflows/release-native.yml` (`workflow_dispatch`) | Medium (hardware/time) |

---

## 9. Evidence & Reporting Notes

### 9.1 Git evidence

```text
git status --short
 D .github/workflows/deploy-website.yml
 M TODO.md
 M native-app/src/core/annotation_render.rs
 M native-app/src/core/annotations.rs
 M native-app/src/core/mod.rs
 M native-app/src/core/workflow_test.rs
 M native-app/src/main.rs
 M native-app/ui/overlay.slint
?? PROJECT_AUDIT_REPORT.md
?? native-app/src/core/interaction.rs
?? native-app/ui/icons/check.svg
?? native-app/ui/icons/move.svg
?? native-app/ui/icons/x.svg

git branch -vv
* feat/annotation-ux-mouse-interactions cfd8a4c fix(ci): guard native release jobs to version tags
  dev                                        cfd8a4c [origin/dev] ...
  master                                     89b7722 [origin/master] fix(ui): restore text annotation typing
  ... (other 13 local branches; see §1.5)

git merge-base dev master            -> cfd8a4c681686c96471d4cc5416e3153949745f8
git merge-base --is-ancestor dev master -> exit 0 (dev is an ancestor of master)
git rev-list --count dev..master     -> 12
git rev-list --count master..dev     -> 0
git rev-list --count HEAD..dev       -> 0
git rev-list --count dev..HEAD       -> 0
git rev-parse HEAD                   -> cfd8a4c681686c96471d4cc5416e3153949745f8
git describe --tags --always         -> v1.0.0-25-gcfd8a4c
git diff --stat                      -> 8 files changed, 2743 insertions(+), 848 deletions(-)
git diff --cached --stat             -> (empty)
```

Remote state: `git ls-remote --heads origin` returned `dev = cfd8a4c…`, `master = 89b7722…`, plus the feature branches listed in §1.5; the current branch was not present. `gh` was unavailable, so GitHub Issues/Releases/Actions data is unverified.

### 9.2 Commands and outputs (local checks)

| Working directory | Command | Observed output / exit |
|---|---|---|
| `E:\Projects\carambola\native-app` | `cargo fmt --all -- --check` | exit 0, no output |
| `E:\Projects\carambola\native-app` | `cargo test --locked --all-targets` | exit 0; `test result: ok. 146 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s` |
| `E:\Projects\carambola\native-app` | `cargo clippy --locked --all-targets` | exit 0; `carambola-native (bin)` 34 warnings (4 duplicates); `(bin test)` 40 warnings (18 duplicates); `winit (build script)` 1 warning |
| `E:\Projects\carambola\native-app` | `./tools/Test-ReleaseMetadata.ps1` | `Release metadata validation tests passed.` |
| `E:\Projects\carambola\website` | `npx tsc --noEmit` | exit 0, no output |
| `E:\Projects\carambola` | `git ls-remote --heads origin` | exit 0; remote refs listed in §1.5 |
| `E:\Projects\carambola` | `Get-Command gh` | no result (`gh` not installed) |

### 9.3 Not verified / limitations

- **No runtime verification** of the desktop app: tray icon/menu operation, tray menu held open >500 ms, global hotkeys on Turkish-Q/Caps Lock, multi-monitor DPI transitions, physical screen capture, clipboard paste in third-party apps, OCR with installed language packs, Windows toast banner display, Start Menu shortcut creation, or file dialogs.
- **No release build** (`cargo build --release`), no installer build, no signing verification, no SHA-256 verification of artifacts, and no `cargo check`/clippy with `-D warnings` (the project's release workflow expects these checks, but they were not all run here).
- **No GitHub Actions execution** or GitHub Releases API inspection; claims about workflow failure modes C5 are derived from workflow definitions and GitHub Actions context rules, not a live run.
- **No website production build** (`npm run build` / `vite build`); only TypeScript type-checking was run.
- **Prior audit document:** `PROJECT_AUDIT_REPORT.md` was already present untracked and dated 2026-12-11. Its findings were independently re-verified where cited in this report; it was not treated as evidence by itself. Its own presence in the working tree is reported in §1.2.
- **Concurrent change:** `TODO.md` was modified externally between the first and final inspection (became empty). Final snapshot values are reported; attribution to any actor is unknown.
- **No secrets exposed:** no API keys, tokens, passwords, credentials, or sensitive environment values were read or written into this report. Only source-controlled technical content and local test outputs are included.

### 9.4 How to reproduce the key evidence

- Git state: `git status`, `git branch -vv`, `git log --oneline -15`, `git tag -l`, `git rev-list --left-right --count dev...master`, `git diff --stat dev...master`.
- Uncommitted feature work: `git diff -- native-app/src/main.rs native-app/ui/overlay.slint native-app/src/core/annotations.rs native-app/src/core/annotation_render.rs native-app/src/core/workflow_test.rs native-app/src/core/mod.rs`; read the untracked `native-app/src/core/interaction.rs`.
- Master comparison: `git show master:native-app/Cargo.toml`, `git show master:native-app/ui/overlay.slint`, `git show master:.github/workflows/release-native.yml`, `git log --oneline dev..master`, `git diff --name-status dev...master`.
- Verification checks: run the commands in §9.2 from the stated directories.

---

*End of report. This document is the only file created or modified by this audit.*
