# Carambola — Comprehensive Project Audit & Senior-Level Code Review

**Repository:** `E:\Projects\carambola`  
**Audit Date:** 2026-12-11  
**Active Branch Audited:** `feat/annotation-ux-mouse-interactions` (`HEAD` = `cfd8a4c681686c96471d4cc5416e3153949745f8`, with uncommitted working-tree changes)  
**Comparison Branches Inspected:** `dev` (`cfd8a4c`), `origin/dev` (`cfd8a4c`), `master` / `origin/master` (`89b7722`, tag `v1.2`)  
**Audit Mode:** Strictly read-only inspection + non-destructive local validation commands. No source code, configuration, or Git state was modified.

---

## A. Executive Summary

### Overall Engineering Assessment

Carambola's native Rust + Slint migration is **architecturally promising at its core** and shows genuine engineering discipline in several hard areas of Windows desktop development: checked pixel-buffer arithmetic, atomic file writes, isolated system-tray threading, RAII Win32 clipboard guards, immutable capture buffers, and real root-cause debugging (including a surgical 11-line fix to a genuine upstream `winit` Win32 fullscreen-exit bug).

However, **the repository in its current state is NOT production-ready**—and the current feature branch (`feat/annotation-ux-mouse-interactions`) has **critical blockers** spanning Git/release governance, Rust/Win32 memory safety, WinRT lifetime management, Slint licensing compliance, UI-thread performance, and a regression in the newly redesigned compact text editor.

Most notably, **branch governance has fractured**: `master` (`89b7722`, `v1.2.0`, tag `v1.2`) has moved **8 commits ahead of `dev` (`cfd8a4c`, `v1.1.1`)**, carrying an entire Inno Setup Windows installer, an in-app WinHTTP/BCrypt auto-updater, Windows startup integration, CI fixes, `i-slint-backend-testing`, and a verified 24 px Fluent `TextEdit` chrome fix (`89b7722`) that were never merged back into `dev`. Because `feat/annotation-ux-mouse-interactions` branched from stale `dev`, it simultaneously **lacks all v1.2 production features**, inherits **three broken release-workflow bugs**, and re-introduced an undersized `36 px` single-line `TextEdit` height (`12 px` inner viewport under Fluent's `24 px` vertical chrome).

### Most Important Strengths

1. **Clean, framework-independent `core/` domain layer** (`native-app/src/core/`): Coordinate transforms (`geometry.rs`), selection math (`selection.rs`), annotation state & undo/redo (`annotations.rs`), software rasterization (`annotation_render.rs`), atomic persistence (`atomic_file.rs`), and pointer priority (`interaction.rs`) are well-isolated from Slint and Win32 handles, enabling fast deterministic unit tests (146 tests run in ~0.16 s).
2. **Checked arithmetic & immutability on image buffers:** `CapturedFrame`, `clipboard::dib_v5_bytes`, and `annotation_render::render` use `checked_mul` / `checked_add` / `try_from` and never mutate the source capture during preview or export.
3. **Thoughtful Win32 resource hygiene in several critical paths:** `ClipboardMemory` transfers `HGLOBAL` ownership strictly after `SetClipboardData` succeeds (`windows.rs:440–486`), `atomic_file::write` uses `O_CREAT|O_EXCL` same-directory temp files + `sync_all` + drop-before-rename (`atomic_file.rs:20–53`), and `tray.rs` handles Explorer restarts via `TaskbarCreated`.
4. **Root-cause Win32 debugging:** The vendored `winit-0.30.13` fix (`window.rs:805–806, 837–844`) fixes a real upstream `WINDOWPLACEMENT.length == 0` / hidden-window flash bug rather than layering timers or window hacks on top.

### Most Important Weaknesses

1. **Critical Rust Undefined Behavior in `tray.rs`:** A raw pointer to `Box<TrayState>` is invalidated by subsequent `Box` mutations and aliased with `&mut TrayState` during nested modal `TrackPopupMenu` re-entrancy (`tray.rs:578–593, 862–933`).
2. **Critical WinRT MTA teardown while `ToastNotification` objects live in `static PENDING_NOTIFICATIONS`** (`windows_notifications.rs:56–65, 87–179`), risking dropped callbacks, leaked temp screenshot PNGs, and post-`RoUninitialize` crashes.
3. **Critical Slint 1.18.1 licensing non-compliance:** Distributing compiled binaries with `slint 1.18.1` (`GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`) while having no `LICENSE` file, explicitly disclaiming any license, and providing zero Slint UI attribution.
4. **Critical Git branch divergence & broken `dev` release workflow:** `dev` (`v1.1.1`) and `feat/annotation-ux-mouse-interactions` are 8 commits behind `master` (`v1.2.0`), missing the installer, updater, startup manager, CI fixes, and Fluent `TextEdit` fix (`89b7722`).
5. **High-severity Win32 GDI bugs & UI-thread performance bottlenecks:** Missing `GdiFlush()` before reading `CreateDIBSection` pixels (`annotation_render.rs:670–688`); uncached GDI DC/Font creation on every mouse-move hover and drag tick (up to 20 GDI create/destroy cycles per mouse event); full-crop-size `CreateDIBSection` allocation and full-frame pixel scan per text annotation; and a 4,187-line `main.rs` monolith built around 14 independent `Arc<Mutex<...>>` fields with `.expect(...)` panics.

### Production Readiness Assessment

| Target | Verdict | Rationale |
|---|---|---|
| `feat/annotation-ux-mouse-interactions` (current working tree) | **Not ready to merge or release** | Diverged 8 commits behind `master` (`v1.2.0`), compact `TextEdit` inner viewport regresses to `12 px` on Fluent (`36 - 24 px`), uncached GDI hover churn, missing `GdiFlush()`, tray UB, WinRT MTA teardown, Slint licensing gap, unstaged deletion of `deploy-website.yml`, and zero physical desktop verification. |
| `dev` (`cfd8a4c`, `v1.1.1`) | **Not ready for release** | Stale relative to `master` (`v1.2.0`), broken `release-native.yml` (3 CI failure bugs), same tray UB / WinRT MTA / GDI / licensing issues. |
| `master` (`89b7722`, `v1.2.0`) | **Usable beta / needs hardening before wider distribution** | Has installer, updater, startup registration, fixed CI, and headless Slint text test (`i-slint-backend-testing`), but still carries the Slint license gap, tray UB, WinRT MTA / OCR `RoInitialize` issues, unsigned binaries, and `main.rs` architectural monolith. |

---

## B. Architecture Assessment

### Current Architecture

Carambola (`native-app/`) is a single-binary Rust + Slint Windows desktop application structured in three layers:

1. **`src/core/` (17 modules):** Pure Rust domain logic (display topology, physical/logical geometry, selection gestures, annotation document + undo/redo, software renderer, pointer interaction priority, atomic file I/O, PNG export, DIBv5 encoding, OCR result normalization, settings, hotkey config, session FSM).
2. **`src/platform/` (6 Windows/shared modules + experimental macOS/Linux adapters):** Win32 screen capture (`BitBlt`/`GetDIBits`), clipboard, file/folder dialogs, WinRT OCR, WinRT Toast notifications, dedicated Win32 tray/hotkey message-pump thread, `ITaskbarList` overlay removal, and opt-in `WinEventHook` window diagnostics.
3. **`src/main.rs` (4,187 lines) + `ui/overlay.slint` (1,083 lines):** Slint component host, event-loop wiring, thread dispatch, toolbar/text-editor layout orchestration, and Winit window-event hooking (`ScaleFactorChanged`, `Focused`, `ModifiersChanged`).

**Is Rust + Slint + Win32 appropriate for this product?**  
**Yes.** Replacing Tauri/WebView2 with a native Rust + Slint binary is the right architectural choice for a latency-sensitive, low-RAM tray screenshot tool. The separation of `src/core/` from `src/platform/` and `ui/` is sound in principle.

### Architectural Strengths

- **Clear dependency direction in `core/`:** `core/` does not depend on `slint` or `platform/` (with one controlled exception: `#[cfg(target_os = "windows")]` GDI text rendering/measurement inside `core/annotation_render.rs`).
- **Single-source physical pixel coordinates:** Captured frames and annotations live strictly in physical pixels (`u32` / `ImagePoint`), with logical UI coordinates converted at boundaries via `FrameViewport` / `ViewportToFrame` / `ViewportToImage`.
- **Pure pointer-priority state machine (`core/interaction.rs`):** Extracting `resolve_pointer_down`, `ActivePointerDrag`, and `should_show_movable_cursor` made the 4-tier mouse model testable without a windowing backend.

### Architectural Weaknesses & Structural Risks

1. **`src/main.rs` God-File & Fragmented Mutex Soup (`main.rs:530–596`, 4,187 lines):**
   - `SelectionState` holds **14 separate `Arc<Mutex<...>>` / `Arc<AtomicBool>` fields** (`frame`, `crop`, `bounds`, `geometry`, `active_kind`, `active_drag`, `last_pointer`, `viewport`, `editor`, `text_position`, `text_awaiting_position`, `ocr_cancellation`, `toolbar_snapshot`, `toolbar_drag`).
   - State transitions (`schedule_capture_close`, `reset_to_new_selection`, `on_request_capture`, `on_cancel_selection`, `finish_selection_gesture`) manually reset 10–15 Slint properties and 8–10 mutexes in **five separate places**, creating high drift risk (e.g., `on_cancel_selection` else-branch vs `schedule_capture_close`, or `RepositionTextDraft` having its message wiped by `show_text_editor`).
   - Almost all of `SelectionState` is only accessed on the Slint UI thread—yet it uses `Arc<Mutex<...>>` everywhere (even triggering `clippy::arc_with_non_send_sync` on `TrayService` at `main.rs:2548`) and calls `.lock().expect(...)` ~120 times, so a single panic while holding any lock poisons the app permanently.
2. **Dual Source of Truth Between Rust and Slint UI Properties:**
   - Layout constants (`TOOLBAR_DESIGN_WIDTH = 466`, `TEXT_EDITOR_WIDTH = 260`, `text-entry-content-height`, `size-menu` and `color-palette` popup rectangles in `toolbar_contains` at `main.rs:884–926`) are duplicated verbatim between `overlay.slint` and `main.rs`. Changing any coordinate in `.slint` silently breaks hit-testing or clamping in Rust.
   - `text_position` (`SelectionState`), `editor.text_draft()`, and `overlay.get_text_entry_visible()` track the same "is text editor open" concept in three places.
3. **Synchronous Software Re-rasterization of the Full Crop on Every Pointer Move (`main.rs:2335–2365`):**
   - Every mouse-move while drawing or dragging an annotation clones the full crop RGBA buffer, allocates a full-crop `AnnotationLayer`, re-rasterizes **every** annotation from scratch on the UI thread, copies pixels into a new `SharedPixelBuffer`, and uploads a new `slint::Image`. At 4K (33.2 MB RGBA), this scales poorly with both resolution and annotation count.
4. **Selection Resize vs. Annotation Coordinate Invariant Violation (`main.rs:1469–1516`):**
   - Annotations live in crop-relative coordinates `(0..crop.width, 0..crop.height)`. Moving the crop preserves `(width, height)`, so annotations stay valid. **Resizing** the crop changes `(x, y, width, height)`, yet `finish_selection_gesture` neither translates annotations by `(old_x - new_x, old_y - new_y)` nor warns/clips them—causing annotations to shift against desktop content or silently vanish when failing `Annotation::validate`.
5. **Direct Win32 Coupling Inside `core/annotation_render.rs`:**
   - `core/annotation_render.rs` embeds `windows::Win32::Graphics::Gdi` directly under `#[cfg(target_os = "windows")]` rather than behind a `TextRenderer` / `TextMeasurer` trait injected from `platform/`. This blurs the `core` vs `platform` boundary and makes non-Windows tests execute an entirely different bitmap font than Windows production.

### Recommended Architectural Improvements

1. **Split `main.rs` into focused application-controller modules** (`app/controller.rs`, `app/pointer.rs`, `app/export.rs`, `app/toolbar.rs`, `app/settings.rs`) and replace the 14 UI-thread `Arc<Mutex<...>>` fields with a single `Rc<RefCell<OverlaySessionState>>` on the UI thread, cloning only immutable `Arc<CapturedFrame>` / `Vec<Annotation>` snapshots to export/OCR worker threads.
2. **Centralize session-state resets** into one `OverlaySessionState::reset_to_idle(&mut self, overlay: &OverlayPrototype)` / `reset_to_selecting(...)` method so no Slint property or drag flag can ever be missed.
3. **Define an explicit policy for resizing a crop with existing annotations** (translate annotations by `(old_rect.x - new_rect.x, old_rect.y - new_rect.y)` and clamp/confirm if any become out-of-bounds, or prompt via the existing discard confirmation dialog).
4. **Separate the cached background `CapturedFrame` from the annotation overlay layer** so Slint composites the transparent `annotation_image` over the static cropped region (only re-compositing with the crop when a `Mosaic` annotation is present or on final export).

---

## C. Findings

Findings are ordered by severity and priority. Every finding is verified against inspected files and line numbers.

### Critical Findings

#### C1. Rust Undefined Behavior (Aliasing / Stacked Borrows Violation) in Win32 Tray Window Procedure
- **Location:** [native-app/src/platform/tray.rs](file:///E:/Projects/carambola/native-app/src/platform/tray.rs#L578-L593), [L640](file:///E:/Projects/carambola/native-app/src/platform/tray.rs#L640), [L683-L696](file:///E:/Projects/carambola/native-app/src/platform/tray.rs#L683-L696), [L733](file:///E:/Projects/carambola/native-app/src/platform/tray.rs#L733), [L862-L908](file:///E:/Projects/carambola/native-app/src/platform/tray.rs#L862-L908), [L931-L1010](file:///E:/Projects/carambola/native-app/src/platform/tray.rs#L931-L1010)
- **Problem:**
  1. `run_tray_thread` allocates `let mut state = Box::new(TrayState { ... })` (`L578`), casts `&mut *state` to `*mut c_void` (`L593`) stored in `GWLP_USERDATA` (`L846`), and continues mutating `state` through the `Box` (`L640`, `L683`, `L686`, `L733`). Under Rust's aliasing rules, using `Box`'s unique pointer invalidates derived raw pointers.
  2. In `tray_window_proc`, `L908` constructs `let state = &*state_pointer;` and passes it to `show_tray_menu(window, state)` (`L933`). Inside `show_tray_menu`, `TrackPopupMenu` (`L991`) runs a **nested modal Win32 message loop** on the same thread. While that menu is open, the 500 ms `WM_TIMER` (`L877`), `WM_INPUTLANGCHANGE` (`L877`), `TRAY_UPDATE_HOTKEY_MESSAGE` (`L862`), `WM_HOTKEY` (`L883`), or `TaskbarCreated` (`L901`) re-enters `tray_window_proc` and creates **`&mut TrayState`** (`L864`, `L878`, `L884`, `L902`) while `show_tray_menu` still holds a live `&TrayState` (dereferenced again at `L1005–L1007`).
  3. `WM_NCDESTROY` is never handled to clear `GWLP_USERDATA` to `0`.
- **Why It Matters / Failure Scenario:** Holding the tray context menu open for >500 ms triggers `WM_TIMER` re-entrancy, simultaneously holding `&TrayState` and `&mut TrayState` — immediate Rust UB (LLVM `noalias` miscompilation or torn state). Rapid double right-clicks can also re-enter `show_tray_menu`.
- **Recommended Fix:** Store `Box::into_raw(Box::new(RefCell::new(TrayState { ... })))` in `GWLP_USERDATA`, never touch the original `Box` directly, and reclaim via `Box::from_raw` in `WM_NCDESTROY` after clearing `GWLP_USERDATA`. Before `TrackPopupMenu`, clone the shortcut label and `Arc::clone(&callback)`, drop the `RefCell` borrow, and guard re-entry with `menu_open: bool`.
- **Severity / Priority:** **Critical / P0**

#### C2. WinRT MTA Torn Down While `ToastNotification` COM Proxies Remain Alive in `static PENDING_NOTIFICATIONS`
- **Location:** [native-app/src/platform/windows_notifications.rs](file:///E:/Projects/carambola/native-app/src/platform/windows_notifications.rs#L38-L67), [L87-L88](file:///E:/Projects/carambola/native-app/src/platform/windows_notifications.rs#L87-L88), [L127-L179](file:///E:/Projects/carambola/native-app/src/platform/windows_notifications.rs#L127-L179); invoked from one-shot `thread::spawn` in [native-app/src/main.rs](file:///E:/Projects/carambola/native-app/src/main.rs#L174)
- **Problem:** Each notification spawns a short-lived thread that calls `RoInitialize(RO_INIT_MULTITHREADED)` (`L56`), registers `Activated`/`Dismissed`/`Failed` WinRT delegates, stores `PendingNotification { _toast, _preview }` in `static PENDING_NOTIFICATIONS`, calls `notifier.Show(&toast)`, and immediately returns—dropping `ComApartment` and calling `RoUninitialize()` (`L65`).
- **Why It Matters / Failure Scenario:** When no other thread holds an MTA reference, `RoUninitialize()` tears down the process-wide MTA while live `ToastNotification` proxies and delegates remain in the static `Mutex<Vec<_>>`. Event callbacks can fail to fire (permanently leaking COM objects and `%TEMP%\Carambola\ToastPreviews\carambola-toast-*.png` screenshot thumbnails) or invoke `IUnknown::Release()` against an uninitialized apartment, causing an access violation. Additionally, `static OnceLock` never runs `Drop` on process exit, orphaning preview PNGs on disk.
- **Recommended Fix:** Run notifications on a single long-lived worker thread (fed by `mpsc::channel`) that keeps `RoInitialize(RO_INIT_MULTITHREADED)` alive for the app lifetime and drains `PENDING_NOTIFICATIONS` before `RoUninitialize()` on shutdown. Sweep stale `carambola-toast-*.png` files at startup.
- **Severity / Priority:** **Critical / P0**

#### C3. Severe Git Branch Divergence (`dev` / Current Branch 8 Commits Behind `master` v1.2.0)
- **Location:** Git branches `dev` (`cfd8a4c`), `feat/annotation-ux-mouse-interactions` (`cfd8a4c`), and `master` / `origin/master` (`89b7722`, tag `v1.2`)
- **Problem:** Eight production commits were pushed directly to `master` and never merged back into `dev`, including:
  - `cb31505` (Inno Setup installer `installer/windows/carambola.iss`, `scripts/build-windows-installer.ps1`, `windows_startup.rs`, package rename `carambola-native` → `carambola`, rewritten notifications),
  - `cc995ff` (in-app auto-updater `core/updater.rs` + `platform/windows_updater.rs`),
  - `4323c9b`, `2cfb89a`, `a8f0bea` (CI release workflow fixes),
  - `dfd52e3` (version bump to `1.2.0`),
  - `89b7722` (`fix(ui): restore text annotation typing` + `i-slint-backend-testing` + `24 px` Fluent `TextEdit` chrome fix).
- **Why It Matters / Failure Scenario:** `feat/annotation-ux-mouse-interactions` forked from stale `dev` (`v1.1.1`). Merging it into `dev` or `master` will trigger major merge conflicts across `main.rs`, `overlay.slint`, `Cargo.toml`, `Cargo.lock`, and `RELEASE_NOTES.md`, and risks silently regressing v1.2 production features (installer, updater, startup, text-typing fix).
- **Recommended Fix:** Sync `dev` with `origin/master` (`89b7722`) first, then rebase `feat/annotation-ux-mouse-interactions` onto the synced base and re-verify all interactions and `i-slint-backend-testing` tests before merging.
- **Severity / Priority:** **Critical / P0**

#### C4. Slint 1.18.1 License Non-Compliance on Distributed Binaries
- **Location:** [native-app/Cargo.toml](file:///E:/Projects/carambola/native-app/Cargo.toml#L17-L27), [README.md](file:///E:/Projects/carambola/README.md#L125-L126), [website/src/App.tsx](file:///E:/Projects/carambola/website/src/App.tsx#L32)
- **Problem:** `slint 1.18.1` is licensed under `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`. Carambola has no `LICENSE` file, no `license` field in `Cargo.toml`, explicitly states *"No license has been selected yet / No particular license or reuse right is implied"*, and contains zero Slint attribution in the UI (`overlay.slint`).
- **Why It Matters / Failure Scenario:** Publishing compiled Windows binaries on GitHub Releases without complying with either GPL-3.0 (releasing Carambola under GPL-3.0-only with `LICENSE`) or Slint Royalty-Free 2.0 (displaying required Slint attribution) or holding a paid Commercial license creates direct legal/licensing exposure.
- **Recommended Fix:** Choose and document a compliant Slint license path immediately: either add a `GPL-3.0-only` `LICENSE` + `Cargo.toml` `license = "GPL-3.0-only"`, or add the required Slint Royalty-Free 2.0 attribution badge/notice in Settings/About + docs, and enforce with `cargo-deny`.
- **Severity / Priority:** **Critical / P0**

#### C5. Three Guaranteed Failure Bugs in `.github/workflows/release-native.yml` (on `dev` & Current Branch)
- **Location:** [.github/workflows/release-native.yml](file:///E:/Projects/carambola/.github/workflows/release-native.yml#L24), [L46-L51](file:///E:/Projects/carambola/.github/workflows/release-native.yml#L46-L51), [L116](file:///E:/Projects/carambola/.github/workflows/release-native.yml#L116), [L136](file:///E:/Projects/carambola/.github/workflows/release-native.yml#L136)
- **Problem:** On `dev` and the current feature branch:
  1. `L24` uses `${{ runner.temp }}` in job-level `env:`, which is invalid in GitHub Actions expressions.
  2. `L46–L51` expects `gh api .../releases/tags/$TAG` to return 404 for a new release, leaving `$LASTEXITCODE` non-zero at step end and failing the `pwsh` step.
  3. `L136` queries `gh api .../releases/tags/$TAG` while the release is still a `--draft` (`L116`); GitHub's `/releases/tags/{tag}` endpoint only returns **published** releases and returns 404 for drafts.
- **Why It Matters / Failure Scenario:** Any release tag cut from `dev` or this branch fails deterministically in CI before publishing. (Already fixed on `master`, reinforcing C3.)
- **Recommended Fix:** Reconcile with `master`'s fixed workflow (and keep `workflow_dispatch` recovery + draft lookup by release ID).
- **Severity / Priority:** **Critical (on `dev`) / P0**

---

### High Findings

#### H1. Compact Text Editor Regression: `36 px` Height Leaves Only `12 px` Usable Viewport Under Slint Fluent Chrome
- **Location:** [native-app/ui/overlay.slint](file:///E:/Projects/carambola/native-app/ui/overlay.slint#L186), [native-app/src/core/interaction.rs](file:///E:/Projects/carambola/native-app/src/core/interaction.rs#L35-L41), [L316-L321](file:///E:/Projects/carambola/native-app/src/core/interaction.rs#L316-L321); compare with `master` commit `89b7722`
- **Problem:** `overlay.slint:186` sets `text-entry-content-height: max(36px, min(108px, 18px + root.text-entry-line-count * 18px))`. However, commit `89b7722` on `master` already proved via `i-slint-backend-testing` that **Slint's Fluent `TextEdit` reserves `24 px` of internal vertical padding/border (`12 px` top + `12 px` bottom)**, requiring `max(42px, min(132px, 24px + line_count * 18px))` to leave an `18 px` viewport for `font-size: 13px`. At `36 px` total height, `text-input.visible-height` is only `12 px` — smaller than the `13 px` font!
- **Why It Matters / Failure Scenario:** On Windows (Fluent style), single-line text typing clips vertically or forces vertical scroll fighting inside the 1-line box. Existing tests on this branch missed this because they only asserted pure-Rust `text_editor_content_height(1) >= 36.0` and `include_str!("../ui/overlay.slint")` rather than instantiating `OverlayPrototype` with `i-slint-backend-testing`.
- **Recommended Fix:** Raise the base chrome constant in `overlay.slint` and `interaction.rs` to `24 px` (`max(42px, min(114px, 24px + line_count * 18px))`, still giving a compact `83 px` single-line panel at `260 px` width) and port `master`'s `i-slint-backend-testing` test asserting `text-input.visible-height >= 18.0` on 1 line and `>= 36.0` on 2 lines.
- **Severity / Priority:** **High / P0**

#### H2. Missing `GdiFlush()` Before Reading `CreateDIBSection` Pixels After `TextOutW`
- **Location:** [native-app/src/core/annotation_render.rs](file:///E:/Projects/carambola/native-app/src/core/annotation_render.rs#L670-L688)
- **Problem:** `windows_text::draw` loops over `TextOutW(dc, x, y, line)` (`L670`) and immediately reads raw DIB memory `dib` (`L676–L688`) without calling `GdiFlush()`.
- **Why It Matters / Failure Scenario:** Windows GDI batches drawing operations; Microsoft's `CreateDIBSection` contract explicitly requires `GdiFlush()` before CPU reads of `ppvBits`. Without it, multi-line or rapid text draws can read partially/unrendered zeroed pixels, producing missing or truncated text in previews or exported PNGs.
- **Recommended Fix:** Call `let _ = GdiFlush();` immediately after the `TextOutW` loop before reading `dib`.
- **Severity / Priority:** **High / P0**

#### H3. Uncached Win32 GDI DC & Font Creation on Every Mouse-Move Hover and Move-Drag Tick
- **Location:** [native-app/src/core/annotation_render.rs](file:///E:/Projects/carambola/native-app/src/core/annotation_render.rs#L16-L23), [L421-L520](file:///E:/Projects/carambola/native-app/src/core/annotation_render.rs#L421-L520); [native-app/src/core/annotations.rs](file:///E:/Projects/carambola/native-app/src/core/annotations.rs#L174-L176), [L392](file:///E:/Projects/carambola/native-app/src/core/annotations.rs#L392), [L1289-L1352](file:///E:/Projects/carambola/native-app/src/core/annotations.rs#L1289-L1352); [native-app/src/main.rs](file:///E:/Projects/carambola/native-app/src/main.rs#L714-L715), [L742](file:///E:/Projects/carambola/native-app/src/main.rs#L742)
- **Problem:**
  1. On **every** canvas mouse-move hover event, `update_hover_cursor` (`main.rs:742`) unconditionally calls `hit_test_annotations_at_logical`, even when `Ctrl` is NOT held and `active_tool != Text` (when both hit results are immediately discarded).
  2. `hit_test_annotations_at_logical` runs **both** `editor.annotation_at` and `editor.text_annotation_at_with_tolerance`, each doing a 2-pass scan (`hit_test_direct` + `hit_test_grab_fallback`). Each pass calls `windows_text::measure`, which allocates and destroys a kernel GDI `HDC` (`CreateCompatibleDC`) + `HFONT` (`CreateFontW`) + UTF-16 buffers per text annotation.
  3. During a text move drag, `translate_clamped` (`annotations.rs:392`) calls `measured_bounds_for` again on every pointer-move tick even though text content/style never changes during a move.
- **Why It Matters / Failure Scenario:** With 5 text annotations and a 500–1000 Hz mouse moving across empty space, Carambola performs **4 × 5 = 20 GDI DC/Font create+destroy cycles per pointer event (10,000–20,000/sec)** on the UI thread, causing cursor lag and kernel GDI lock contention.
- **Recommended Fix:** Cache measured `(width, height)` alongside `Text` annotations (recomputed only when text or `TextStyle` changes) and skip hit-testing on hover when `!modifiers.is_annotation_move_modifier() && active_tool != AnnotationTool::Text`. Combine `annotation_at` and `text_annotation_at` into one pass when both are needed.
- **Severity / Priority:** **High / P1**

#### H4. Full-Crop-Size `CreateDIBSection` Allocation, Zero-Fill, and Full-Image Scan Per Text Annotation
- **Location:** [native-app/src/core/annotation_render.rs](file:///E:/Projects/carambola/native-app/src/core/annotation_render.rs#L554-L688)
- **Problem:** `windows_text::draw` allocates a 32-bit DIB sized to the **entire** `layer.width × layer.height`, zeroes every byte (`L611`), draws a small text block, and scans all `width × height` pixels (`L676–L688`) to alpha-blend.
- **Why It Matters / Failure Scenario:** On a 4K crop (`3840×2160` = 33.2 MB RGBA) with 5 text annotations, each frame during drag/typing allocates, zeroes, and scans **166 MB** of DIB memory (41.5M pixels) on top of `render_composite`'s 66.4 MB clone + layer buffer, causing noticeable drag stutter on 4K displays.
- **Recommended Fix:** Measure the text bounding box first (with AA/italic margin), clip to `(0..layer.width, 0..layer.height)`, allocate a DIB only for that clipped sub-rect, draw offset by `(-clip_x, -clip_y)`, call `GdiFlush()`, and blend only the clipped sub-rect.
- **Severity / Priority:** **High / P1**

#### H5. Changing Color or Size While Text Editor Is Open Steals Keyboard Focus from `TextEdit`
- **Location:** [native-app/src/main.rs](file:///E:/Projects/carambola/native-app/src/main.rs#L3247-L3294), [native-app/ui/overlay.slint](file:///E:/Projects/carambola/native-app/ui/overlay.slint#L551-L600)
- **Problem:** Both `on_annotation_color_changed` (`main.rs:3268`) and `on_annotation_size_level_selected` (`main.rs:3293`) unconditionally call `overlay.invoke_focus_selection()`, which executes `escape-scope.focus()`. Both toolbar controls are intentionally enabled while `text-entry-visible == true` so users can style active text drafts.
- **Why It Matters / Failure Scenario:** A user opens the text editor, types a word, changes color or font size from the toolbar, and resumes typing — keystrokes are silently dropped (or invoke `Ctrl+C`/`Ctrl+S` shortcuts) because focus was stolen from `text-input` onto `escape-scope`. Similarly, after `RepositionTextDraft` (`main.rs:1712`), `text-entry-visible` stays `true -> true`, so `changed text-entry-visible` never re-focuses `text-input`.
- **Recommended Fix:** Add an explicit `callback focus-text-input();` in `overlay.slint` (`text-input.focus()`) and call it whenever `overlay.get_text_entry_visible() && !overlay.get_text_entry_awaiting_position()` instead of `invoke_focus_selection()`.
- **Severity / Priority:** **High / P1**

#### H6. Resizing a Selection Crop with Existing Annotations Silently Shifts or Vanishes Annotations
- **Location:** [native-app/src/main.rs](file:///E:/Projects/carambola/native-app/src/main.rs#L1469-L1516), [native-app/src/core/annotation_render.rs](file:///E:/Projects/carambola/native-app/src/core/annotation_render.rs#L68-L70)
- **Problem:** `finish_selection_gesture` only resets `state.editor` for `GestureKind::Create` (`L1470`). For `GestureKind::Resize(_)`, the crop's `(x, y, width, height)` changes while `editor` keeps old crop-relative coordinates untouched.
- **Why It Matters / Failure Scenario:** Dragging the top/left resize handle shifts every existing annotation away from the desktop UI element it pointed at; shrinking the right/bottom handle causes annotations outside `(new_width, new_height)` to fail `Annotation::validate` and silently disappear while still occupying undo history.
- **Recommended Fix:** On `GestureKind::Resize(_)`, translate all annotations by `(old_rect.x as f64 - new_rect.x as f64, old_rect.y as f64 - new_rect.y as f64)` (or clip/confirm discard if any annotation would leave the resized crop).
- **Severity / Priority:** **High / P1**

#### H7. Missing `RoInitialize(RO_INIT_MULTITHREADED)` in WinRT OCR + Unchecked `OcrEngine::MaxImageDimension()`
- **Location:** [native-app/src/platform/windows.rs](file:///E:/Projects/carambola/native-app/src/platform/windows.rs#L582-L628); spawned from [native-app/src/main.rs](file:///E:/Projects/carambola/native-app/src/main.rs#L3608)
- **Problem:** `recognize_text` runs on a fresh `thread::spawn` without initializing WinRT (`RoInitialize`), casts `frame.width() as i32` without `try_from`, and never checks `OcrEngine::MaxImageDimension()` (typically `2600 px` on Windows).
- **Why It Matters / Failure Scenario:** OCR can fail with `CO_E_NOTINITIALIZED` when no MTA is active in the process, and fails with `E_INVALIDARG` on full-width crops on 4K (`3840 px`) or ultrawide (`5120 px`) monitors.
- **Recommended Fix:** Guard `recognize_text` with an RAII `RoInitialize(RO_INIT_MULTITHREADED)` / `RoUninitialize` scope (dropping all WinRT objects before uninit), downscale crops exceeding `OcrEngine::MaxImageDimension()`, use `i32::try_from`, and call `bitmap.Close()`.
- **Severity / Priority:** **High / P1**

#### H8. Missing STA COM Init Before `SHBrowseForFolderW(BIF_NEWDIALOGSTYLE)` + `MAX_PATH` Truncation + 64 KB Stack Buffer
- **Location:** [native-app/src/platform/windows.rs](file:///E:/Projects/carambola/native-app/src/platform/windows.rs#L361-L438), [main.rs](file:///E:/Projects/carambola/native-app/src/main.rs#L2409)
- **Problem:** `main.rs:2409` disables Winit OLE init (`with_drag_and_drop(false)`), so COM STA is uninitialized on the UI thread before the first capture. Opening Settings → Choose Folder calls `SHBrowseForFolderW` with `BIF_NEWDIALOGSTYLE` (`L412`, which MSDN requires STA COM for), allocates a 64 KB stack array (`[0u16; 32_768]` at `L407`), and truncates selected paths to `MAX_PATH` (`[0u16; 260]` at `L425`).
- **Why It Matters / Failure Scenario:** Folder picker can malfunction before the first screenshot or fail on paths > 259 chars; non-UTF-8 `OsStr` initial directories are silently dropped via `.to_str()` (`L313`, `L405`).
- **Recommended Fix:** Migrate to Vista+ Common Item Dialogs (`IFileOpenDialog` with `FOS_PICKFOLDERS` and `IFileSaveDialog`) behind an STA `CoInitializeEx(COINIT_APARTMENTTHREADED)` RAII guard using `OsStrExt::encode_wide()`.
- **Severity / Priority:** **High / P1**

#### H9. Hotkey Self-Conflict on Re-Recording `Ctrl+Shift+S`, Caps Lock Rejection, and Unconditional `Alt+Backtick` Hijacking
- **Location:** [native-app/src/platform/tray.rs](file:///E:/Projects/carambola/native-app/src/platform/tray.rs#L374-L448), [L683](file:///E:/Projects/carambola/native-app/src/platform/tray.rs#L683); [native-app/src/platform/windows.rs](file:///E:/Projects/carambola/native-app/src/platform/windows.rs#L46-L113); [native-app/src/core/hotkey.rs](file:///E:/Projects/carambola/native-app/src/core/hotkey.rs#L36-L137)
- **Problem:**
  1. `HotkeyConfig::DEFAULT.normalize_legacy_letter()` stores lowercase `'s'` (`115`), whereas recording `Ctrl+Shift+S` stores uppercase `'S'` (`83`). `tray.rs:383` compares `requested == self.hotkey` (`83 != 115`), registers a second hotkey ID for the same `(modifiers, vk)`, and fails with `ERROR_HOTKEY_ALREADY_REGISTERED` against itself.
  2. Recording `Ctrl+S` with Caps Lock ON produces `'S'`, causing `VkKeyScanExW` to demand Shift and reject the shortcut (`windows.rs:78–109`).
  3. `ALT_BACKTICK_HOTKEY_ID` (`tray.rs:683`) unconditionally registers `Alt+\`` — on Turkish-Q, `VkKeyScanExW('`')` maps to `VK_OEM_COMMA`, globally hijacking `Alt+,` from every Windows app and conflicting if the user binds `Alt+\`` / `Alt+,`.
  4. `HotkeyConfig::is_supported_virtual_key` accepts mouse buttons `0x01..=0x07` and `validate()` allows both `key_character != 0` and `virtual_key != 0` simultaneously.
- **Why It Matters / Failure Scenario:** Users get false "shortcut is taken by another application" errors when re-recording the default shortcut, cannot record shortcuts with Caps Lock on, and lose `Alt+,` in other apps on Turkish-Q layouts.
- **Recommended Fix:** Normalize ASCII letters to lowercase in `HotkeyConfig::from_recorded_key`, compare `(modifiers, virtual_key)` in `replace_hotkey`, reject `key_character != 0 && virtual_key != 0` and mouse VKs in `HotkeyConfig::validate`, and unregister/skip `ALT_BACKTICK_HOTKEY_ID` on conflict or make it opt-in.
- **Severity / Priority:** **High / P1**

#### H10. Cross-Thread `SendMessage` (`WM_GETTEXT`) Deadlock Between Tray Thread and UI Thread Under Diagnostics
- **Location:** [native-app/src/platform/window_diagnostics.rs](file:///E:/Projects/carambola/native-app/src/platform/window_diagnostics.rs#L334-L335), [L958-L964](file:///E:/Projects/carambola/native-app/src/platform/window_diagnostics.rs#L958-L964); [native-app/src/platform/tray.rs](file:///E:/Projects/carambola/native-app/src/platform/tray.rs#L184), [L231](file:///E:/Projects/carambola/native-app/src/platform/tray.rs#L231), [L944-L1003](file:///E:/Projects/carambola/native-app/src/platform/tray.rs#L944-L1003)
- **Problem:** `show_tray_menu` on the tray thread calls `trace_native_operation` (`tray.rs:944, 981, 986, 1003`), which synchronously sends `WM_GETTEXT` (`GetWindowTextW`) to all process HWNDs including the UI thread's Overlay/Settings windows, while the UI thread synchronously blocks on the tray thread in `SendMessageW` (`tray.rs:184`) and `worker.join()` (`tray.rs:231`).
- **Why It Matters / Failure Scenario:** When window diagnostics are enabled (`CARAMBOLA_WINDOW_DIAGNOSTICS=1` or `--features window-diagnostics`), opening/closing the tray menu concurrently with hotkey changes or shutdown causes a permanent AB-BA deadlock.
- **Recommended Fix:** Use `trace_native_window_brief` on the tray thread and replace `GetWindowTextW` with `SendMessageTimeoutW(..., SMTO_ABORTIFHUNG, 50, ...)` for cross-thread HWNDs.
- **Severity / Priority:** **High / P1**

#### H11. `FindWindowW(None, title)` Lookup Vulnerable to Foreign Window Title Collisions
- **Location:** [native-app/src/platform/windows.rs](file:///E:/Projects/carambola/native-app/src/platform/windows.rs#L268-L284), [L299](file:///E:/Projects/carambola/native-app/src/platform/windows.rs#L299), [L398](file:///E:/Projects/carambola/native-app/src/platform/windows.rs#L398), [L1017](file:///E:/Projects/carambola/native-app/src/platform/windows.rs#L1017)
- **Problem:** `activate_overlay`, `save_png_dialog`, and `pick_save_directory` locate Carambola's own windows via `FindWindowW(None, title)` instead of `raw_window_handle` (which `settings_hwnd` already uses at `L117–L135`).
- **Why It Matters / Failure Scenario:** Any higher Z-order window (browser tab, IDE, or untrusted process) with title `"Carambola screenshot selection"` or `"Carambola Settings"` causes `FindWindowW` to return the foreign HWND, fail the PID check, and break overlay activation and modal dialog ownership.
- **Recommended Fix:** Delete `find_app_window` and pass `&slint::Window` (extracting the exact HWND via `raw_window_handle`).
- **Severity / Priority:** **High / P1**

#### H12. Foreground Activation Fragility & Redundant Double `invoke_from_event_loop` Hop
- **Location:** [native-app/src/platform/windows.rs](file:///E:/Projects/carambola/native-app/src/platform/windows.rs#L252-L266), [L1006-L1033](file:///E:/Projects/carambola/native-app/src/platform/windows.rs#L1006-L1033); [native-app/src/platform/tray.rs](file:///E:/Projects/carambola/native-app/src/platform/tray.rs#L339); [native-app/src/main.rs](file:///E:/Projects/carambola/native-app/src/main.rs#L3830)
- **Problem:** `TrayState::dispatch` already schedules onto the Slint event loop (`tray.rs:339`), and `main.rs:3830` wraps it in a second `invoke_from_event_loop`. `tray.rs` never calls `AllowSetForegroundWindow(std::process::id())`, and `activate_overlay` discards `SetForegroundWindow`'s return value (`windows.rs:1027`).
- **Why It Matters / Failure Scenario:** Triggering capture from a global hotkey/tray while another app is active can leave the overlay without keyboard focus, sending `Escape`/`Ctrl+C`/`Ctrl+S` to the underlying app; opening Settings can fail foreground focus and display an error banner.
- **Recommended Fix:** Remove the duplicate `invoke_from_event_loop`, call `AllowSetForegroundWindow(std::process::id())` on the tray thread before dispatching, and check/log `SetForegroundWindow` failure in `activate_overlay`.
- **Severity / Priority:** **High / P2**

#### H13. `ensure_start_menu_shortcut()` Runs STA COM (`IShellLinkW`) on an MTA Thread and Races on Every Export
- **Location:** [native-app/src/platform/windows_notifications.rs](file:///E:/Projects/carambola/native-app/src/platform/windows_notifications.rs#L87-L90), [L181-L246](file:///E:/Projects/carambola/native-app/src/platform/windows_notifications.rs#L181-L246)
- **Problem:** Instantiates STA-only `CLSID_ShellLink` inside an MTA thread, rewrites `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Carambola Screenshot Notifications.lnk` on every single screenshot export without a lock, and hardcodes `%APPDATA%` instead of `SHGetKnownFolderPath(&FOLDERID_Programs, ...)`.
- **Why It Matters / Failure Scenario:** Rapid back-to-back exports race on `STGM_READWRITE` (`STG_E_SHAREVIOLATION`), causing notifications to fail; redirected Start Menu folders are missed.
- **Recommended Fix:** Guard shortcut setup with a `OnceLock`/`Mutex` (rewrite only if missing or target/AUMID differs), resolve `FOLDERID_Programs` via `SHGetKnownFolderPath`, and run `IShellLinkW` on an STA thread (or register `HKCU\Software\Classes\AppUserModelId\...`).
- **Severity / Priority:** **High / P2**

#### H14. Unstaged Deletion of `.github/workflows/deploy-website.yml` & Missing CI Quality/Security Gates
- **Location:** Working tree (`D .github/workflows/deploy-website.yml`), [.github/workflows/windows-native-tests.yml](file:///E:/Projects/carambola/.github/workflows/windows-native-tests.yml#L27-L39), [.github/workflows/release-native.yml](file:///E:/Projects/carambola/.github/workflows/release-native.yml#L27-L60)
- **Problem:**
  1. `.github/workflows/deploy-website.yml` is deleted in the working tree while still documented in `PROJECT_STRUCTURE.md:9` and `README.md:106–107`.
  2. Neither workflow passes `-- -D warnings` to `cargo clippy` (currently **34 bin + 42 test Clippy warnings** silently pass CI).
  3. `windows-native-tests.yml:39` runs `cargo test --locked` (omitting `--all-targets`), never checks `--features window-diagnostics`, never caches Cargo, never builds `website/`, and runs no `cargo audit` or `cargo deny`.
  4. All GitHub Actions (`actions/checkout@v4`, `dtolnay/rust-toolchain@stable`) use mutable tags rather than pinned 40-char commit SHAs.
- **Why It Matters / Failure Scenario:** Warnings and broken feature builds slip into `master`; supply-chain compromise of a mutable action tag compromises release signing/publishing; committing the working tree breaks website deployment.
- **Recommended Fix:** Confirm whether `deploy-website.yml` deletion is intentional; add `-- -D warnings` (after cleaning existing warnings), pin Actions to SHAs, add `--all-targets`, `--features window-diagnostics`, `Swatinem/rust-cache`, `cargo audit`, and `cargo deny`.
- **Severity / Priority:** **High / P1**

---

### Medium Findings

#### M1. `AnnotationGeometry::translate_clamped` Teleports Near-Edge Text and Traps Oversized Text at `0.0`
- **Location:** [native-app/src/core/annotations.rs](file:///E:/Projects/carambola/native-app/src/core/annotations.rs#L387-L403)
- **Problem:** `Annotation::validate` allows text placed at any `position.x <= width` even when `position.x + rendered.width > width`. However, `translate_clamped` clamps `x` to `0.0 ..= (max_x - rendered.width).max(0.0)`.
- **Failure Scenario:** A user places `"Long label"` near the right edge and drags it `1 px` vertically — it suddenly jumps dozens of pixels left. Text wider than a narrow crop snaps permanently to `x = 0.0` and cannot be adjusted horizontally.
- **Recommended Fix:** Preserve existing overhang on perpendicular drags via `let upper_x = (max_x - rendered.width).max(position.x.min(max_x)).clamp(0.0, max_x);` (or clamp initial placement consistently).
- **Severity / Priority:** **Medium / P2**

#### M2. `annotations_for_render` Assigns Stale `order = document.len()` to Drafts, Causing Wrong Z-Order After Undo/Delete
- **Location:** [native-app/src/core/annotations.rs](file:///E:/Projects/carambola/native-app/src/core/annotations.rs#L1576-L1597)
- **Problem:** Uncommitted drafts receive `order: self.document.len() as u64`, whereas `AnnotationDocument::add` assigns monotonically increasing `self.next_order` (never decremented on undo/delete/clear).
- **Failure Scenario:** After undoing an earlier annotation when a `Mosaic` has `order = 2` and `document.len() == 1`, a newly drawn Pen/Arrow/Text preview renders at `order = 1` **underneath** the Mosaic (getting pixelated while drawing), then pops **above** the Mosaic upon mouse release.
- **Recommended Fix:** Assign `order: self.document.next_order` (or `u64::MAX`) to uncommitted drafts.
- **Severity / Priority:** **Medium / P2**

#### M3. Single-Click in Mosaic Tool Fails With `Err` Due to Brittle Error-String Matching
- **Location:** [native-app/src/core/annotations.rs](file:///E:/Projects/carambola/native-app/src/core/annotations.rs#L1558-L1574) vs [L557-L562](file:///E:/Projects/carambola/native-app/src/core/annotations.rs#L557-L562)
- **Problem:** `AnnotationEditor::finish` ignores zero-sized shape/arrow drafts by matching exact error strings, but omits `"mosaic bounds must be finite, non-empty, and within the selected image"`.
- **Failure Scenario:** Clicking without dragging in the Mosaic tool logs a warning (`Could not finish annotation: mosaic bounds...`) instead of returning `Ok(false)`.
- **Recommended Fix:** Use a typed `ValidationError::EmptyGeometry` enum or explicit geometry check before calling `document.add`.
- **Severity / Priority:** **Medium / P2**

#### M4. Hover Cursor vs. Click Action Contradiction for Saved Text Near Selection Resize Edges
- **Location:** [native-app/src/core/interaction.rs](file:///E:/Projects/carambola/native-app/src/core/interaction.rs#L219-L267)
- **Problem:** `should_show_movable_cursor` does not inspect `selection_hit`, showing the `move` cursor over saved text near a crop border, while `resolve_pointer_down` checks `SelectionHit::Resize(_)` before `hit_text_id` and starts resizing the crop instead of moving/editing the text.
- **Failure Scenario:** User sees a `move` cursor on a text annotation near the crop edge, clicks to grab/edit it, and unintentionally resizes the screenshot selection.
- **Recommended Fix:** Include `selection_hit` in `HoverCursorContext` (or let an exact `hit_text_id` inside selection bounds take precedence over `SelectionHit::Resize(_)` in Text mode).
- **Severity / Priority:** **Medium / P2**

#### M5. `RepositionTextDraft` Status Message Overwritten Immediately by `show_text_editor` & Open Toolbar Popups Never Dismiss on Canvas Click
- **Location:** [native-app/src/main.rs](file:///E:/Projects/carambola/native-app/src/main.rs#L634), [L1710-L1712](file:///E:/Projects/carambola/native-app/src/main.rs#L1710-L1712), [L1589-L1680](file:///E:/Projects/carambola/native-app/src/main.rs#L1589-L1680)
- **Problem:** `L1711` sets `"Text position updated."`, and `L1712` calls `show_text_editor(...)`, which resets `text_entry_message` to `""` (`L634`). Separately, clicking the canvas while `color-palette-open` or `size-menu-open` is true leaves those popups floating open over the canvas.
- **Recommended Fix:** Pass an optional message to `show_text_editor` (or set the message after calling it), and close `color-palette-open`/`size-menu-open` on canvas pointer-down outside the toolbar.
- **Severity / Priority:** **Medium / P2**

#### M6. `ViewportToFrame::validate(1.0)` Rejects Valid Windows at 175%–300% Fractional/High Windows DPI
- **Location:** [native-app/src/core/geometry.rs](file:///E:/Projects/carambola/native-app/src/core/geometry.rs#L79-L93), [L132-L153](file:///E:/Projects/carambola/native-app/src/core/geometry.rs#L132-L153)
- **Problem:** `validate(1.0)` enforces a fixed `1.0` **physical**-pixel tolerance. At 175% (`1920/1.75 = 1097.14`), 225% (`3840/2.25 = 1706.67`), or 250% DPI, a 1-logical-pixel rounding difference from Slint/winit yields `1.75–2.5` physical pixels of error (`> 1.0`), causing `transform_for` to reject **all** pointer events.
- **Recommended Fix:** Scale the tolerance by `scale_factor` (`tolerance_px.max(self.scale_factor)`), which still rejects genuine DPI mismatches (hundreds of pixels).
- **Severity / Priority:** **Medium / P2**

#### M7. `CaptureSession` Lacks a Generation Token; Stale Worker `finish()` Can Clobber a New Session
- **Location:** [native-app/src/core/session.rs](file:///E:/Projects/carambola/native-app/src/core/session.rs#L11-L61)
- **Problem:** `finish(&self)` unconditionally stores `IDLE` (`L50`). If capture #1 is cancelled while its worker thread is still running and capture #2 starts immediately, capture #1's late error/cleanup `finish()` resets capture #2 to `IDLE`, allowing overlapping capture sessions.
- **Recommended Fix:** Pack a monotonic session generation into an `AtomicU64` and require a `SessionToken` on `capture_ready`/`finish`/`cancel`.
- **Severity / Priority:** **Medium / P2**

#### M8. `ensure_png_extension` Rejects Legitimate Dotted Filenames (`report.v1.2`) and Accepts Empty Paths
- **Location:** [native-app/src/core/export.rs](file:///E:/Projects/carambola/native-app/src/core/export.rs#L27-L36)
- **Problem:** `path.extension()` sees `"2"` on `"report.v1.2"` and rejects it; `PathBuf::from("")` returns `Ok("")`.
- **Recommended Fix:** Verify `path.file_name().is_some()`, accept `.png` case-insensitively, and append `.png` rather than rejecting arbitrary dots in filename stems (or reject only known non-PNG formats).
- **Severity / Priority:** **Medium / P2**

#### M9. `TempPreviewFile` Handle-Drop Ordering, Crash Orphan Leaks, UNC/Extended-Path URI Corruption, and Unnecessary 4K Clone
- **Location:** [native-app/src/core/notification_preview.rs](file:///E:/Projects/carambola/native-app/src/core/notification_preview.rs#L17-L21), [L58-L93](file:///E:/Projects/carambola/native-app/src/core/notification_preview.rs#L58-L93), [L107-L129](file:///E:/Projects/carambola/native-app/src/core/notification_preview.rs#L107-L129)
- **Problem:** On write error (`L76–L77`), `fs::remove_file(&path)` runs before `drop(file)` (Windows open-handle conflict); `local_file_uri` corrupts `\\server\share\a.png` (`file:////...`) and `\\?\C:\a.png`; `thumbnail()` clones the entire 4K RGBA buffer (`L18`) and `TempPreviewFile::create` calls `file.sync_all()` for a disposable temp thumbnail; crash/exit leaves sensitive screenshot PNGs in `%TEMP%\Carambola\ToastPreviews\`.
- **Recommended Fix:** `drop(file)` before `remove_file`; borrow `&[u8]` in `thumbnail()`; drop `sync_all()` on temp preview; normalize UNC/`\\?\` paths in `local_file_uri`; sweep stale temp PNGs at startup.
- **Severity / Priority:** **Medium / P2**

#### M10. `AppSettings` Load TOCTOU, Unchecked Read-Only Save Dir, Empty Env-Var Relative Path, and OneDrive Redirected Pictures
- **Location:** [native-app/src/core/settings.rs](file:///E:/Projects/carambola/native-app/src/core/settings.rs#L29-L42), [L57-L111](file:///E:/Projects/carambola/native-app/src/core/settings.rs#L57-L111)
- **Problem:** `load()` checks `path.exists()` before `read_to_string()` (TOCTOU); `validate_save_directory` only tests `read_dir` (accepts read-only folders); empty `APPDATA=""` yields a relative path `Carambola\settings.json`; hardcoded `%USERPROFILE%\Pictures` misses OneDrive Known Folder Move (`FOLDERID_Pictures`).
- **Recommended Fix:** Read directly and match `ErrorKind::NotFound`, filter empty env vars, test writability with a probe file in `validate_save_directory`, and resolve `FOLDERID_Pictures` via `SHGetKnownFolderPath` on Windows.
- **Severity / Priority:** **Medium / P2**

#### M11. `AnnotationEditor::begin_move_annotation` Does Not Clear `self.text_draft`
- **Location:** [native-app/src/core/annotations.rs](file:///E:/Projects/carambola/native-app/src/core/annotations.rs#L1355-L1376)
- **Problem:** Unlike `begin`, `begin_text_annotation`, and `begin_text_edit`, `begin_move_annotation` clears `self.draft` but leaves `self.text_draft` intact, which would allow `annotations_for_render` to apply both drafts simultaneously if ever called while `text_draft` is set.
- **Recommended Fix:** Add `self.text_draft = None;` in `begin_move_annotation`.
- **Severity / Priority:** **Medium / P3**

#### M12. Windows Desktop Integration Reliability Issues (Clipboard Retry, Taskbar Re-Entry, DPI Manifest, Multi-Monitor Targeting, DWM Flush, Tray Shutdown/Polling, Settings Flash)
Grouped here by module to avoid repeating platform-integration root causes:
- **Clipboard (`windows.rs:466–580`, `clipboard.rs:27–30`):** Zero retries on `OpenClipboard` (fails immediately when `Win+V` / RDP clipboard listeners hold it briefly); publishes only top-down `BI_BITFIELDS` `CF_DIBV5` (some legacy apps flip or fail without bottom-up `BI_RGB` or `"PNG"`).
- **Taskbar (`taskbar.rs:93–158`, `main.rs:2836–2882`):** Calls `DeleteTab` *before* `show()` on 2nd+ captures and returns `true` even when `delete_tab` fails, suppressing deferred retry; does not re-apply after Explorer restart. Prefer `WS_EX_TOOLWINDOW` or hidden owner HWND.
- **Missing Windows `RT_MANIFEST` & Strict DPI Init (`windows.rs:713–718`, `assets/carambola.rc:1–27`):** No embedded `PerMonitorV2` / ComCtl32 v6 / Win10-11 `supportedOS` manifest; `SetProcessDpiAwarenessContext` returning `ERROR_ACCESS_DENIED` (e.g., Windows Compatibility DPI override) fatally aborts app startup.
- **Multi-monitor `Fullscreen::Borderless(None)` heuristic (`main.rs:2782–2844`):** Relies on `MonitorFromWindow` after `set_position` rather than explicitly passing `Fullscreen::Borderless(Some(target_monitor))`, risking wrong-monitor fullscreen on first capture or mixed-DPI adjacent monitors.
- **`DwmFlush()` hard-abort & double `SelectObject` (`windows.rs:917, 934, 969, 1000–1004`):** `DwmFlush()` errors (RDP/virtual adapters) abort capture instead of warning; `SelectObject` return value at `L917` is unchecked and restored twice on success.
- **Tray shutdown hang, clobbered `GetLastError`, and 2 Hz idle polling (`tray.rs:221–236, 326–332, 715–724`):** `Drop` can stall on `worker.join()` if `TrackPopupMenu` is open (`EndMenu()` not called); `trace_event` overwrites `GetLastError()` before `log::error!`; uncoalesced 500 ms `SetTimer` wakes CPU 2×/sec forever and lags behind UWP (`ApplicationFrameWindow`) layout switches.
- **Settings re-open flash & Win10 white titlebar (`windows.rs:137–250`):** Re-installs subclass on every open (resetting `first_paint_done = 0`), lacks null checks on `brush`/`dc`, omits `DWMWA_USE_IMMERSIVE_DARK_MODE` (Win10 dark titlebar), and spams `log::warn!` on Win10 for `DWMWA_CAPTION_COLOR`.
- **Severity / Priority:** **Medium / P2**

#### M13. Software Rasterizer Overdraw & Alpha Accumulation + Unnecessary Empty Layer Composites
- **Location:** [native-app/src/core/annotation_render.rs](file:///E:/Projects/carambola/native-app/src/core/annotation_render.rs#L169-L195), [L337-L397](file:///E:/Projects/carambola/native-app/src/core/annotation_render.rs#L337-L397)
- **Problem:** `line()` stamps a full filled disc every `0.5 px` (~36× overdraw at stroke width 18 px, and up to 16,384 segments per ellipse); semi-transparent `StrokeColor` accumulates alpha unevenly; `render_composite` scans and clears the full layer even when empty.
- **Recommended Fix:** Track `layer_dirty: bool` to skip empty composites, and rasterize segments via capsule SDF within padded segment bounds.
- **Severity / Priority:** **Medium / P2**

#### M14. Experimental macOS Adapter: AppleScript Newline Injection & Missing `@autoreleasepool`
- **Location:** [native-app/src/platform/macos.rs](file:///E:/Projects/carambola/native-app/src/platform/macos.rs#L40-L42), [L61-L99](file:///E:/Projects/carambola/native-app/src/platform/macos.rs#L61-L99); [native-app/src/platform/macos_vision.m](file:///E:/Projects/carambola/native-app/src/platform/macos_vision.m#L8-L82)
- **Problem:** `escape_applescript_string` omits `\r`/`\n` (legal in macOS folder names), allowing AppleScript breakout in `osascript`; `carambola_vision_ocr` runs on a Rust worker thread without `@autoreleasepool`, leaking Objective-C objects.
- **Recommended Fix:** Pass paths via `osascript` `on run argv` (zero string interpolation) and wrap `carambola_vision_ocr` in `@autoreleasepool { ... }`.
- **Severity / Priority:** **Medium / P3** (experimental non-release target)

#### M15. Dependency Bloat, Unused Features/Crates, and Undocumented Vendored `winit-0.30.13`
- **Location:** [native-app/Cargo.toml](file:///E:/Projects/carambola/native-app/Cargo.toml#L17-L74), [native-app/vendor/winit-0.30.13/](file:///E:/Projects/carambola/native-app/vendor/winit-0.30.13/)
- **Problem:**
  - `renderer-femtovg` (`Cargo.toml:20`) is enabled even though Windows explicitly selects `renderer_name("software")` (`main.rs:2407`).
  - Slint's `"system-tray"` feature (`Cargo.toml:24`) is enabled but unused (custom Win32 tray in `tray.rs`).
  - `objc2` / `objc2-app-kit` (`Cargo.toml:69–70`) have 0 references in `src/`.
  - `cc` and `embed-resource` (`Cargo.toml:31–32`) are unconditional cross-OS build dependencies.
  - 214 files / 2.55 MB of `winit-0.30.13` are vendored for an 11-line Win32 patch with no `CARAMBOLA_PATCH.md`, and `GetWindowPlacement`'s return value remains unchecked (`window.rs:807`).
  - No `[profile.release]` optimization (`lto`, `strip`, `codegen-units`) -> 16.5 MB release EXE.
- **Recommended Fix:** Prune unused deps/features, target-scope build-deps, document the `winit` patch + track upstreaming, and add `[profile.release]` tuning.
- **Severity / Priority:** **Medium / P3**

#### M16. Documentation & Website Drift From Live Implementation
- **Location:** [website/src/App.tsx](file:///E:/Projects/carambola/website/src/App.tsx#L25-L56), [native-app/WINDOWS_MANUAL_REGRESSION.md](file:///E:/Projects/carambola/native-app/WINDOWS_MANUAL_REGRESSION.md#L3-L27), [README.md](file:///E:/Projects/carambola/README.md#L37-L47), [ARCHITECTURE.md](file:///E:/Projects/carambola/ARCHITECTURE.md#L21-L35), [PROJECT_STRUCTURE.md](file:///E:/Projects/carambola/PROJECT_STRUCTURE.md#L9-L16)
- **Problem:**
  - `website/src/App.tsx:25,53` advertises **8 annotation colors** (app has **5**) and `"Capture Screen"` (tray says `"New Screenshot"`).
  - `WINDOWS_MANUAL_REGRESSION.md` references obsolete `"Phase 8.4"`, `"primary monitor"` (now cursor monitor), and nonexistent `"Done"` button, and has no checks for the new mouse model.
  - None of the docs describe the new 4-tier mouse interaction model (middle-drag selection move, `Ctrl+Left` annotation move, Text drag-vs-edit) or `interaction.rs`.
  - `PROJECT_STRUCTURE.md:16` mislabels developer UIA script `Watch-TaskbarUiAutomation.ps1` as `"user-facing tools"`.
- **Recommended Fix:** Update docs and website copy in sync with the rebased feature branch.
- **Severity / Priority:** **Medium / P3**

#### M17. `master`'s In-App Updater Reliability & Hardening Gaps (Relevant When Rebasing)
- **Location:** `master:native-app/src/platform/windows_updater.rs` (`L128–L268`)
- **Problem:** While `master`'s WinHTTP + BCrypt SHA-256 updater is well-structured, three issues warrant fixing before next release:
  1. Temp directories (`%TEMP%\carambola-update-*`) and downloaded installers are never deleted after `run_handoff` completes or fails.
  2. `wait_for_parent_exit(parent_id)` opens the parent PID and calls `WaitForSingleObject(INFINITE)` — if the parent exits rapidly and Windows recycles the PID, handoff can hang indefinitely.
  3. Because installers are unsigned, SHA-256 verification against `SHA256SUMS.txt` on the same GitHub Release protects against CDN/transit corruption, **not** against a compromised GitHub release/account.
- **Recommended Fix:** Pass an inherited/named exit event handle (or parent creation timestamp check + timeout) instead of bare PID wait; clean up `carambola-update-*` on handoff completion and app startup; adopt Authenticode signing and verify the signer certificate in `validate_downloaded_installer`.
- **Severity / Priority:** **Medium / P2** (on `master`)

---

### Low & Informational Findings

- **L1 (`lifecycle.rs:43–58`):** `overlay_shortcut` omits `alt`/`meta` checks — on Turkish/European keyboards, `AltGr` sets `Ctrl+Alt`, risking accidental `Ctrl+S`/`Ctrl+C` triggers.
- **L2 (`windows.rs:640, 697`, `main.rs:2984`):** `diagnose_cursor_motion()` calls `std::env::var_os("CARAMBOLA_CURSOR_DIAGNOSTICS")` on **every** mouse-move event; cache in `OnceLock<bool>`.
- **L3 (`windows.rs:19–34`):** `SingleInstanceGuard` only maps `ERROR_ALREADY_EXISTS` to `Ok(None)`; if an elevated instance holds the `Local\` mutex, a standard launch fails with `ERROR_ACCESS_DENIED` instead of exiting cleanly.
- **L4 (`atomic_file.rs:20–53`):** `fs::rename` on Windows lacks a short retry loop for transient Defender/OneDrive `ERROR_SHARING_VIOLATION` locks, and `.carambola-save-*.tmp` files are not marked `FILE_ATTRIBUTE_HIDDEN`.
- **L5 (`display.rs:53, 60`):** `PhysicalBounds` has `pub` fields; `right == i32::MIN` causes `self.right - 1` underflow. Compute in `i128` or encapsulate fields.
- **L6 (`tray.rs:70–74`):** `.encode_utf16().take(info.len() - 1)` can split a UTF-16 surrogate pair in balloon text.
- **L7 (`window_diagnostics.rs:497, 690, 872`):** `EnumChildWindows` returning `FALSE` on childless windows logs false-positive errors; `TASKBAR_ROOTS`/`PROCESS_IMAGE_CACHE` go stale over time; `redact_user_profile` lacks a path-separator check (`C:\Users\Ali` partially redacts `C:\Users\Alice`).
- **L8 (`selection.rs:100–153`):** On tiny crops (`width <= 10 px` or `height <= 10 px` logical), resize handles cover the entire interior, making drawing/text placement unreachable.
- **L9 (`ocr.rs:8`):** `OcrCompletion` derives `Debug` with raw recognized `text`; implement a redacting `Debug` impl so future debug logs cannot accidentally leak screen PII/passwords.
- **L10 (`export.rs:8–19`):** `PngEncoder::new` uses default compression; `CompressionType::Fast` + `FilterType::Sub` significantly reduces 4K save latency.
- **L11 (Workspace Hygiene):** No `.gitattributes` (causing LF/CRLF git warnings), `TODO.md` contains an informal Turkish ChatGPT prompt reminder, and **~53.05 GB** of stale ignored build folders (`src-tauri/` = 51.25 GB across 7 old Tauri target dirs, `native-app/target-cursor-opaque/` = 1.50 GB, root `node_modules/` = 121 MB, `release-artifacts/` = 171 MB) sit in the workspace.

---

## D. Performance Assessment

### Identified Bottlenecks (Evidence-Backed)

1. **Per-Hover & Per-Drag GDI Object Churn (UI Thread — High Impact):**  
   `update_hover_cursor` (`main.rs:742`) → `hit_test_annotations_at_logical` (`main.rs:714–715`) → `windows_text::measure` (`annotation_render.rs:421–520`) creates and destroys a Win32 `HDC` and `HFONT` **up to 4× per text annotation on every mouse-move event**, even when neither `Ctrl` is pressed nor `Text` is selected. During text drags, `translate_clamped` repeats this every move event.
2. **Full-Crop `CreateDIBSection` Allocation & Full-Frame Pixel Scan per Text Annotation (UI Thread — High Impact):**  
   `windows_text::draw` (`annotation_render.rs:554–688`) allocates, zeroes, and iterates over the entire `crop.width × crop.height × 4` bytes for *every* text annotation on *every* live preview redraw. On a 4K crop (`33.2 MB`) with 5 text annotations, each redraw churns **166 MB** of DIB memory plus `66.4 MB` for `render_composite` (`source.pixels().to_vec()` + `AnnotationLayer`).
3. **Full-Crop Synchronous Re-render + Image Upload on Every Mouse Move (`main.rs:2335–2365`):**  
   Drawing with Pen/Arrow/Shapes or moving any annotation calls `refresh_annotation_preview` synchronously on the UI thread, running `render_composite` (cloning the full crop) and `SharedPixelBuffer::clone_from_slice` on every pointer move, coupled with Slint's CPU-only `software` renderer (`main.rs:2407`).
4. **Heavy Stamp Overdraw in Software Rasterizer (`annotation_render.rs:337–397`):**  
   `line()` steps every `0.5 px` and stamps a filled disc of radius `width / 2` per step (~36× pixel overdraw at size level 5 = `18 px`; ellipses subdivide into up to 16,384 segments).
5. **Minor Per-Move / Per-Export Overheads:**  
   `diagnose_cursor_motion` reads `CARAMBOLA_CURSOR_DIAGNOSTICS` env var on every mouse-move (`windows.rs:640`); `notification_preview::thumbnail` clones the full 4K frame (`33.2 MB`) before resizing (`notification_preview.rs:18`); `PngEncoder::new` uses default zlib compression on 4K saves (`export.rs:12`); `tray.rs:328` runs a continuous 500 ms idle timer.

### Potential Bottlenecks Requiring Profiling

- **4K Software-Renderer Overlay Compositing Latency:** Slint's `software` renderer repaints the fullscreen `captured-image` + 4 semi-transparent mask rectangles + `annotation-image` on CPU. The existing sampled perf traces (`PREVIEW_TIMING_SAMPLES`, `SELECTION_TIMING_SAMPLES` in `main.rs:41–52`) should be measured at 1080p vs 4K (150% DPI) in both Debug and Release builds.
- **Capture-to-Overlay Latency (`perf.capture.to_show`):** GDI `BitBlt` + `GetDIBits` + `from_bgra32` + `SharedPixelBuffer::clone_from_slice` copies a 4K frame ~3 times before `overlay.show()`.
- **Debug vs. Release Disparity:** Software pixel loops (`blend_over`, `stamp`, `pixelate_region`, `from_bgra32`) are ~15–30× slower in unoptimized `debug` builds; manual performance evaluation must always be performed on `--release` builds.

### Recommended Measurable Benchmarks & Profiling Experiments

1. **Add `criterion` (or `--release` benchmark binary) covering:**
   - `annotation_render::render_composite` on `1920×1080` and `3840×2160` crops with: (a) 0 annotations, (b) 10 Pen/Arrow/Ellipse strokes at size 5, (c) 5 multiline Turkish text annotations, (d) 2 Mosaics + 5 shapes. Target: `< 8 ms` per frame at 1080p, `< 16 ms` at 4K.
   - `editor.annotation_at` / `text_annotation_at_with_tolerance` with 10 text annotations over 1,000 points. Target: `< 50 µs` per call after caching.
   - `CapturedFrame::from_bgra32` + `export::encode_png` (`Default` vs `Fast` compression) on `3840×2160`.
2. **Windows Performance Recorder (WPR/WPA) / ETW trace** during 5 seconds of 500 Hz hovering and dragging on a 4K monitor to measure UI-thread frame drops and GDI handle creation rate (`win32kfull!NtGdiCreateCompatibleDC`).

---

## E. Security and Reliability Assessment

| Surface | Verified Posture | Identified Risks & Realistic Attack Scenarios |
|---|---|---|
| **Clipboard (`windows.rs`, `clipboard.rs`)** | Good RAII `HGLOBAL` ownership; validates clipboard owner HWND belongs to current PID. | No retry on `OpenClipboard` (reliability failure under `Win+V` / RDP). Top-down `CF_DIBV5`-only format can break legacy paste consumers. |
| **File Saving & Paths (`atomic_file.rs`, `export.rs`, `windows.rs`)** | Strong atomic write using same-directory temp file with `create_new(true)` (`O_CREAT\|O_EXCL`, mitigates temp-file symlink attacks) + `OFN_NOCHANGEDIR`. | `ensure_png_extension` rejects valid dotted names; `validate_save_directory` does not check write access; Windows `rename` has no sharing-violation retry; `macos.rs` `osascript` lacks `\r`/`\n` escaping (script injection if a directory name contains a newline on macOS). |
| **Temporary Files (`notification_preview.rs`)** | Uses `create_new(true)` in `%TEMP%\Carambola\ToastPreviews\`. | **Privacy/data-retention risk:** Screenshot thumbnails are written to disk on every Copy/Save and orphaned permanently on crash, kill, or process exit while a toast is pending (compounded by C2 WinRT MTA teardown). Open-handle drop order bug on write error. |
| **Configuration Storage (`settings.rs`)** | Atomic writes to `%APPDATA%\Carambola\settings.json`; safe `serde` defaults. | Load TOCTOU; empty `APPDATA=""` resolves relative path in CWD; missing post-load `capture_shortcut.validate()` inside `AppSettings::load()`. |
| **Windows Permissions & Window Boundaries (`windows.rs`, `tray.rs`)** | Runs unprivileged (`PrivilegesRequired=lowest` on `master` installer). | `FindWindowW(None, title)` allows any local process to spoof/DoS overlay activation and dialog parenting by creating a window with Carambola's title (**H11**). Elevated vs non-elevated `SingleInstanceGuard` returns `ERROR_ACCESS_DENIED` error instead of graceful exit (**L3**). |
| **In-App Updater (`master:windows_updater.rs`)** | HTTPS-only WinHTTP to allowlisted `api.github.com` / `github.com`, strict size caps, BCrypt SHA-256 verification before write and again before launch in handoff. | Unsigned installer (no Authenticode verification; compromised GitHub release can alter both EXE and `SHA256SUMS.txt`); bare PID wait susceptible to PID reuse hang; downloaded temp update folders never cleaned up (**M17**). |
| **Sensitive Info in Logs (`ocr.rs`, `window_diagnostics.rs`)** | Good: OCR text is never logged or put in toast notifications; diagnostics are opt-in and redact `%USERPROFILE%`. | `OcrCompletion` derives `Debug` (future logging risk); `Watch-TaskbarUiAutomation.ps1` logs all taskbar window titles to `%LOCALAPPDATA%`; `redact_user_profile` prefix-matches without separator boundary. |
| **Crash Scenarios & Shutdown Cleanup** | Clean RAII on clipboard/capture/tray handles. | **C1** (tray UB), **C2** (WinRT MTA teardown), **H10** (diagnostics deadlock), ~120 `.lock().expect(...)` panics on poisoned mutexes, and tray `Drop` potential hang if `TrackPopupMenu` is open. |

---

## F. Testing and CI/CD Assessment

### Read-Only Local Validation Results (Executed 2026-12-11)

All Rust commands ran cleanly with MSVC `14.51.36231` and Windows SDK `10.0.26100.0` against the current working tree without modifying any files:

| Check | Command | Exit Code | Result |
|---|---|---|---|
| Formatting | `cargo fmt --all -- --check` | `0` | **Pass** |
| Check | `cargo check --locked` | `0` | **Pass** (13 dead-code warnings) |
| Clippy | `cargo clippy --locked --all-targets` | `0` | **Pass only because `-D warnings` is absent** (34 bin warnings, 42 test warnings) |
| Unit & Workflow Tests | `cargo test --locked --all-targets` | `0` | **Pass — 146 passed, 0 failed** (`0.16 s`) |
| Windows x64 Release Build | `cargo build --locked --release` | `0` | **Pass** (`carambola-native.exe`, 16.6 MB) |
| Release Metadata Script | `./tools/Test-ReleaseMetadata.ps1` | `1` | **Blocked by local PowerShell ExecutionPolicy** (`PSSecurityException: AuthorizationManager check failed`) |
| GitHub Actions Run History | `gh run list --limit 10` | `1` | **Unavailable** (`gh` CLI not installed in local environment) |

> **Important Validation Distinction:** All 146 tests are automated unit/core/Win32-helper tests. **No interactive physical Windows desktop verification** (real mouse/middle-click/Ctrl+Left feel, real Fluent `TextEdit` typing with Turkish IME, multi-monitor DPI transitions, tray menu re-entrancy, or toast dismissal) was performed during this audit.

### Test Quality Analysis

- **Genuine behavioral tests (strength):** Nearly all tests in `core/` (`annotations.rs`, `annotation_render.rs`, `selection.rs`, `geometry.rs`, `interaction.rs`, `settings.rs`, `hotkey.rs`, `atomic_file.rs`, `workflow_test.rs`) genuinely validate pixel output, geometry math, state transitions, and undo/redo contracts.
- **Implementation-detail / source-text test (weakness):** `overlay_slint_uses_default_size_1_and_compact_icon_only_text_editor_buttons` (`main.rs:4156–4183`) only inspects `include_str!("../ui/overlay.slint")` via substring assertions. That gave false confidence and **failed to catch H1** (`36 px` height leaving a `12 px` inner viewport under Fluent's `24 px` chrome), whereas `master`'s `89b7722` used `i-slint-backend-testing` to instantiate `OverlayPrototype` and assert real `text-input.visible-height` and keyboard typing.
- **Weak assertion:** `measures_and_renders_turkish_and_multiline_text_annotations` (`annotation_render.rs:1420–1456`) only asserts `drawn_pixels > 0`, which cannot detect replacement tofu glyphs on non-Windows.

### Critical Missing Regression Tests

1. Headless Slint UI tests (`i-slint-backend-testing`) for: compact `TextEdit` `visible-height >= 18 px` (1 line) and `>= 36 px` (2 lines), Confirm/Cancel icon clicks, Escape-in-`TextEdit`, and toolbar color/size clicks **preserving `TextEdit` focus** (**H1, H5**).
2. Resizing a selection crop while annotations exist (**H6**).
3. Draft preview z-order vs `Mosaic` after `undo`/`delete` (**M2**).
4. Zero-sized single-click in `Mosaic` tool (**M3**).
5. Text annotation dragged vertically near right edge or wider than crop (**M1**).
6. Hover cursor vs click decision when text overlaps a selection resize handle (**M4**).
7. `ViewportToFrame::validate` at 175% / 225% / 250% rounded logical viewports (**M6**).
8. `HotkeyConfig` case-equality on re-recording `Ctrl+Shift+S` and rejection of mouse VKs (**H9**).
9. `CaptureSession` cancel → restart → stale worker `finish()` race (**M7**).
10. `ensure_png_extension` on dotted names (`report.v1.2`) and `local_file_uri` on UNC/`\\?\` paths (**M8, M9**).

### CI/CD Assessment

- `windows-native-tests.yml`: Least-privilege `contents: read` (good), but lacks `-- -D warnings`, `--all-targets` on `cargo test`, `--features window-diagnostics`, Cargo caching, SHA-pinned Actions, `website/` build validation, and `cargo audit` / `cargo deny`.
- `release-native.yml`: Strong release-integrity design (draft-first upload, re-download SHA-256 verification, tag/version checks), **but broken in 3 places on `dev`** (**C5**) and missing `workflow_dispatch` recovery (both fixed on `master`).
- `deploy-website.yml`: Unstaged deletion in working tree (**H14**).

---

## G. Release and Distribution Assessment

### Current Delivery vs. Automatic Update Mechanism

It is critical to distinguish the two diverging states in this repository:

| Capability | `dev` & `feat/annotation-ux-mouse-interactions` (`v1.1.1`) | `master` / `origin/master` (`v1.2.0`, tag `v1.2`) |
|---|---|---|
| Package / Binary Name | `carambola-native` (`carambola-native.exe`) | `carambola` (`Carambola.exe`) |
| Installer | **None** (portable EXE + ZIP only) | **Inno Setup 7.1.1** (`Carambola-Setup-{major}.{minor}.exe`, per-user `%LOCALAPPDATA%\Programs\Carambola`, `PrivilegesRequired=lowest`, mutex checks, Run-key startup registration) |
| In-App Auto-Updater | **None** (delivery is manual GitHub Releases download only) | **Present** (`core/updater.rs` + `platform/windows_updater.rs`: WinHTTP check against GitHub Releases API, SHA-256 verification via BCrypt against `SHA256SUMS.txt`, handoff process waiting for exit before launching Inno Setup) |
| Tag Format | 3-part SemVer enforced (`v1.1.1`) | 2-part tags (`v1.0`, `v1.2`) vs 3-part `Cargo.toml` (`1.2.0`) |
| Authenticode Signing | **None** (SmartScreen warnings) | **None** (SmartScreen warnings) |
| Build Provenance / SBOM | **None** | **None** |
| License Compliance | **Non-compliant** with Slint 1.18.1 (**C4**) | **Non-compliant** with Slint 1.18.1 (**C4**) |

### Release Governance Risks

- **Tag/version drift:** Historical tags mix `v0.1.0`/`v1.0.0`/`v1.1.0` with `v1.0`/`v1.2`; `v1.1.1` was prepared on `dev` without ever being tagged, while `v1.2` already shipped on `master`.
- **Installer vs. Portable User Data Retention:** `master`'s Inno Setup script (`installer/windows/carambola.iss`) properly preserves `%APPDATA%\Carambola\settings.json` across upgrades and removes the `HKCU\...\Run` startup key on uninstall, and refuses to force-kill a running Carambola mutex (safe). However, it does not clean up `%TEMP%\Carambola\ToastPreviews` or `%LOCALAPPDATA%\Carambola\diagnostics` on uninstall.
- **No Code Signing:** Both portable binaries and Inno Setup installers trigger SmartScreen warnings for every end user and weaken the in-app updater's trust boundary (relying solely on GitHub account/release integrity).

---

## H. Technical Debt

### Urgent Technical Debt (Fix Before Merge / Release)

| Item | Location | Impact |
|---|---|---|
| Reconcile `dev` & feature branch with `master` (`89b7722`) | Git branches | Prevents v1.2 feature regression and massive merge conflicts. |
| Fix `tray.rs` raw-pointer aliasing UB + modal `TrackPopupMenu` re-entrancy | `platform/tray.rs` | Eliminates active Rust UB in production tray path. |
| Fix WinRT MTA teardown with static `PENDING_NOTIFICATIONS` + OCR `RoInitialize` | `platform/windows_notifications.rs`, `platform/windows.rs` | Eliminates COM crashes, leaked temp PNGs, and `CO_E_NOTINITIALIZED` OCR failures. |
| Resolve Slint 1.18.1 licensing compliance | Repo root, `Cargo.toml`, `overlay.slint` | Legal blocker for distributing public binaries. |
| Fix compact `TextEdit` height (`24 px` Fluent chrome) + toolbar focus-stealing | `overlay.slint`, `interaction.rs`, `main.rs` | Restores usable single-line typing and uninterrupted text styling. |
| Add `GdiFlush()` + cache GDI text bounds + clip text DIB allocation | `core/annotation_render.rs`, `core/annotations.rs`, `main.rs` | Fixes GDI UB and eliminates 4K/hover UI-thread lag. |
| Fix Crop Resize vs existing annotations + hotkey self-conflict + `FindWindowW` | `main.rs`, `platform/tray.rs`, `platform/windows.rs` | Fixes real functional and reliability bugs. |

### Medium- & Long-Term Technical Debt

| Item | Location | Impact |
|---|---|---|
| Decompose 4,187-line `main.rs` & replace 14 `Arc<Mutex<...>>` with UI-thread `Rc<RefCell<...>>` | `src/main.rs` | Dramatically lowers regression risk and `.expect()` poison crash surface. |
| Remove dead code causing 13 compiler / 34 Clippy warnings (`Selection`, `CapturedFrame::mosaic`, `annotation_render::composite`, `CaptureSession::begin_saving`, `export_should_close_overlay`, `AnnotationDocument::delete`, etc.) | `src/core/*.rs` | Enables `cargo clippy -- -D warnings` in CI. |
| Clean up unused dependencies (`renderer-femtovg` on Windows, `slint/system-tray`, `objc2*`, cross-OS build-deps) and add `[profile.release]` | `native-app/Cargo.toml` | Cuts compile time, dependency surface, and 16.5 MB binary size. |
| Document/upstream 11-line `vendor/winit-0.30.13` patch | `native-app/vendor/winit-0.30.13` | Removes 214-file vendored fork blocking Slint/winit upgrades. |
| Add embedded Windows `RT_MANIFEST` & migrate `SHBrowseForFolderW` / `GetSaveFileNameW` to `IFileDialog` | `assets/carambola.rc`, `platform/windows.rs` | Reliable PMv2 DPI, long-path support, themed dialogs, no STA hazard. |
| Reclaim ~53.05 GB of stale ignored local build dirs (`src-tauri/`, `target-cursor-opaque/`, root `node_modules/`, `dist/`) + add `.gitattributes` | Workspace root | Cleaner repo hygiene and zero CRLF diff noise. |

---

## I. Recommended Roadmap

### 1. Immediate Fixes (Before Merging `feat/annotation-ux-mouse-interactions`)
1. **Rebase onto `origin/master` (`89b7722`)** after fast-forwarding `dev`, and restore/resolve `.github/workflows/deploy-website.yml`.
2. **Fix the compact `TextEdit` Fluent chrome height** (`42 px` minimum / `24 px` chrome) and port `i-slint-backend-testing` tests covering `visible-height`, Confirm/Cancel icon clicks, Escape, and focus retention when changing color/size (**H1, H5**).
3. **Add `GdiFlush()`** before DIB reads (**H2**), **cache text bounds** to eliminate per-hover GDI DC/Font churn (**H3**), and **clip text DIBs** to the text bounding rect (**H4**).
4. **Fix annotation edge cases:** `translate_clamped` near-edge jump (**M1**), draft z-order `next_order` (**M2**), zero-size `Mosaic` click (**M3**), hover-vs-resize-handle priority (**M4**), `RepositionTextDraft` wiped message (**M5**), `begin_move_annotation` clearing `text_draft` (**M11**), and crop resize annotation handling (**H6**).
5. **Run physical Windows desktop manual QA** (100%/125%/150% multi-monitor, Turkish IME, middle-drag, `Ctrl+Left` drag, Undo/Redo).

### 2. Before the Next Production Release (`v1.3.0`)
1. **Resolve Slint licensing compliance** (`GPL-3.0-only` `LICENSE` or Slint Royalty-Free 2.0 UI attribution + `Cargo.toml` `license`) (**C4**).
2. **Eliminate Critical Win32/WinRT safety bugs:** `tray.rs` `RefCell` + `WM_NCDESTROY` + `menu_open` guard (**C1**); dedicated MTA notification worker thread + startup temp PNG sweep (**C2**); WinRT `RoInitialize` + `MaxImageDimension` downscaling in OCR (**H7**).
3. **Fix High Windows reliability bugs:** Hotkey case-normalization/self-conflict/Turkish-Q `Alt+,` (**H9**), diagnostics `SendMessageTimeoutW` deadlock (**H10**), remove `FindWindowW` (**H11**), `AllowSetForegroundWindow` + remove duplicate event-loop hop (**H12**), STA/locked `IShellLinkW` (**H13**), STA COM for folder picker (**H8**).
4. **Harden CI/CD & Updater:** Clean dead code + enable `cargo clippy -- -D warnings`, pin GitHub Actions to commit SHAs, add `cargo audit` / `cargo deny` / `--features window-diagnostics` / `website` checks (**H14**), fix `master` updater temp-dir cleanup and PID-reuse wait (**M17**), and standardize 3-part SemVer tags.
5. **Sync documentation & website:** Update `website/src/App.tsx` (5 colors, `"New Screenshot"`), `README.md`, `ARCHITECTURE.md`, and `WINDOWS_MANUAL_REGRESSION.md` (**M16**).

### 3. Medium-Term Architectural Improvements
1. **Refactor `main.rs`** into modular controllers with single UI-thread `Rc<RefCell<OverlaySessionState>>` and unified state-reset helpers.
2. **Separate annotation rendering from crop compositing** (cached transparent vector layer, dirty-rect or capsule-SDF rasterization) and add `criterion` benchmarks for 1080p/4K frames (**M13**).
3. **Modernize Windows integration:** Embed `RT_MANIFEST`, migrate to `IFileOpenDialog`/`IFileSaveDialog`, add `OpenClipboard` retry + bottom-up DIB/`PNG` format, target explicit `MonitorHandle` for borderless fullscreen, and use `WS_EX_TOOLWINDOW` for overlay taskbar suppression (**M12**).
4. **Add `CaptureSession` generation tokens** (**M7**), fix `ViewportToFrame::validate` at 175%–300% DPI (**M6**), and prune unused `Cargo.toml` deps + tune `[profile.release]` (**M15**).

### 4. Long-Term Product & Engineering Improvements
1. **Authenticode Code Signing + Build Provenance:** Adopt Azure Trusted Signing (or SignPath if open-sourced under GPL-3.0) + `actions/attest-build-provenance`, and enforce signer verification in `windows_updater.rs`.
2. **HDR-Accurate Capture:** Evaluate `Windows.Graphics.Capture` / DXGI Desktop Duplication with tone-mapping fallback so HDR monitors do not capture washed-out GDI pixels.
3. **Upstream the `winit` Win32 Fullscreen Patch:** Submit the 11-line `WINDOWPLACEMENT` fix upstream so `vendor/winit-0.30.13` can be deleted.
4. **Automated UI Integration Harness:** Expand `i-slint-backend-testing` coverage to full pointer-sequence simulations (selection creation → annotation draw → middle-drag crop → `Ctrl+Left` move → undo/redo → export).

---

## J. Final Verdict

- **Is the current codebase structurally sound?**  
  **Partially.** `src/core/` is genuinely clean, well-isolated, and mathematically disciplined. However, `src/main.rs` (4,187 lines, 14 mutexes, duplicated Slint layout math) and the split Git history between `dev` (`v1.1.1`) and `master` (`v1.2.0`) represent real structural weakness that will slow down every future change if left unaddressed.

- **Are there any critical or high-severity issues?**  
  **Yes — 5 Critical and 14 High-severity verified issues**, including active Rust aliasing UB in `tray.rs` (**C1**), WinRT MTA teardown with live static COM objects (**C2**), severe `dev` vs `master` divergence (**C3**), Slint licensing non-compliance (**C4**), broken `dev` release workflow (**C5**), compact `TextEdit` `12 px` Fluent viewport regression (**H1**), missing `GdiFlush()` (**H2**), uncached per-hover GDI object churn and 4K DIB allocation (**H3, H4**), toolbar focus-stealing during text editing (**H5**), crop resize breaking existing annotations (**H6**), and multiple Windows COM/hotkey/deadlock/activation bugs (**H7–H14**).

- **Is the current architecture maintainable?**  
  **In `core/`: yes. In `main.rs` + `platform/`: becoming fragile.** Every new UI feature currently requires editing 4–5 synchronized reset blocks and mutex locks inside a 4,187-line `main.rs` plus mirrored pixel constants in `overlay.slint`. Decomposing `main.rs` and consolidating UI-thread state is essential before adding more annotation or editor features.

- **Is the Windows implementation reliable?**  
  **Moderately reliable in the happy path, fragile at edge cases.** Core capture, clipboard memory transfer, and Explorer-restart tray recovery are solid, and the vendored `winit` fix shows strong Win32 debugging skill. However, tray menu re-entrancy UB (**C1**), WinRT MTA/OCR apartment lifecycle bugs (**C2, H7**), hotkey self-conflict/Turkish-Q `Alt+,` hijacking (**H9**), `FindWindowW` fragility (**H11**), unretried `OpenClipboard`, and missing `RT_MANIFEST` create real production failure modes on diverse Windows machines.

- **Are existing tests sufficient?**  
  **No.** The 146 unit tests provide strong coverage of pure `core/` math and state machines, but there is **zero** headless Slint UI testing on this branch (letting the `36 px` Fluent `TextEdit` viewport regression and color/size focus-stealing slip through), no tests for crop resize with annotations, no tests for 175%–300% fractional DPI, no concurrency tests for `CaptureSession` races, and no automated verification of `platform/` COM/tray lifecycle paths.

- **Is the release pipeline reliable?**  
  **On `dev` / current branch: No** (3 guaranteed failure bugs in `release-native.yml`). **On `master`: Mostly reliable operationally** (draft-first, re-download SHA-256 verification, pinned Inno Setup with Authenticode check), **but not compliant or fully hardened** due to Slint licensing (**C4**), unsigned Carambola outputs, unpinned GitHub Actions, non-failing Clippy, and tag-format inconsistency (`v1.2` vs `v1.1.1`).

- **What are the top five improvements that would provide the greatest engineering value?**
  1. **Reconcile `dev` and `feat/annotation-ux-mouse-interactions` onto `origin/master` (`89b7722`) and resolve Slint 1.18.1 licensing compliance** — unblocks safe merging, preserves v1.2 installer/updater/CI fixes, restores `i-slint-backend-testing`, and removes legal risk.
  2. **Eliminate the Win32/WinRT memory-safety & lifetime bugs (`tray.rs` aliasing UB, dedicated WinRT MTA notification thread, OCR `RoInitialize` + `MaxImageDimension`, and `GdiFlush()`)** — directly prevents intermittent crashes, blank text renders, OCR failures, and leaked temp screenshot files.
  3. **Fix the compact Text Editor UX & annotation performance bottlenecks (`42 px` Fluent `TextEdit` height, focus retention on color/size changes, cached text bounds, clipped text DIBs, and crop-resize annotation handling)** — makes the new annotation UX genuinely smooth and bug-free on 1080p and 4K displays.
  4. **Decompose `main.rs` into modular controllers with single UI-thread `Rc<RefCell<...>>` state and remove dead code** — cuts regression risk dramatically and unlocks `cargo clippy -- -D warnings` in CI.
  5. **Harden Windows integration & CI/CD (replace `FindWindowW` with `raw_window_handle`, fix hotkey self-conflict & Turkish-Q `Alt+,`, add `RT_MANIFEST`, pin GitHub Actions to SHAs, add `cargo audit`/`cargo deny` and headless Slint regression tests)** — raises baseline reliability and supply-chain security to production desktop standards.
