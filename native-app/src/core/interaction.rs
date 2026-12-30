//! Shared pointer-event priority model, drag lifecycle state, and compact text
//! editor geometry helpers.
//!
//! # Pointer-event priority model
//!
//! Canvas pointer input is resolved in a strict four-tier priority order so
//! overlapping controls and gestures cannot conflict:
//!
//! 1. **Toolbar and interactive controls** — toolbar buttons, color palette,
//!    size menu, toolbar drag handle, open text editor panel, confirmation
//!    dialog, and export-busy overlay always retain their normal behavior.
//! 2. **Middle mouse button** — pressing and dragging the middle button moves
//!    the currently selected screenshot region (preserving width/height and
//!    respecting screen boundaries) without modifying annotation-relative
//!    positions.
//! 3. **Ctrl + Left mouse button** — pressing and dragging over any committed
//!    annotation component (text, pen, arrow, shapes, mosaic) moves that
//!    component smoothly. Ctrl + Left over empty space is a safe no-op and
//!    never moves the selection, creates a new selection, or activates text
//!    editing.
//! 4. **Normal Left mouse button** — retains existing selection creation,
//!    selection handle resizing, drawing tools, and text placement/editing.
//!    In the Text tool, pressing an existing saved text annotation transitions
//!    to dragging once movement exceeds `TEXT_DRAG_THRESHOLD_LOGICAL_PX`, or
//!    opens the text editor on release without dragging.

use super::{annotations::AnnotationTool, selection::SelectionHit};

/// Minimum logical-pixel drag distance before a plain Left press on a saved
/// text annotation in Text mode transitions from click-to-edit into moving.
pub const TEXT_DRAG_THRESHOLD_LOGICAL_PX: f64 = 4.0;

/// Modest logical-pixel grab margin used when hit-testing annotations so saved
/// text and thin strokes are comfortable to grab without blocking neighbors.
pub const ANNOTATION_HIT_TOLERANCE_LOGICAL_PX: f64 = 6.0;

/// Compact text editor dimensions (synchronized with `ui/overlay.slint`).
pub const TEXT_EDITOR_WIDTH: f64 = 260.0;
pub const TEXT_EDITOR_MIN_CONTENT_HEIGHT: f64 = 42.0;
pub const TEXT_EDITOR_MAX_CONTENT_HEIGHT: f64 = 114.0;
pub const TEXT_EDITOR_LINE_HEIGHT: f64 = 18.0;
pub const TEXT_EDITOR_BASE_CHROME_HEIGHT: f64 = 41.0;
pub const TEXT_EDITOR_MESSAGE_HEIGHT: f64 = 16.0;
pub const TEXT_EDITOR_AWAITING_POSITION_HEIGHT: f64 = 64.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerButton {
    Left,
    Middle,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerModifiers {
    pub control: bool,
    pub meta: bool,
}

impl PointerModifiers {
    /// Platform-aware Ctrl modifier check used for `Ctrl + Left` annotation
    /// dragging. Slint maps physical Control to `meta` on macOS.
    pub fn is_annotation_move_modifier(self) -> bool {
        #[cfg(target_os = "macos")]
        {
            self.meta
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.control
        }
    }
}

/// Active pointer drag ownership so secondary buttons or stray releases never
/// corrupt or leave a drag stuck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ActivePointerDrag {
    /// Middle mouse button dragging the screenshot selection.
    MiddleMoveSelection,
    /// Normal Left mouse button creating or resizing the screenshot selection.
    LeftSelectionGesture,
    /// Ctrl + Left mouse button moving a committed annotation component.
    CtrlMoveAnnotation { annotation_id: u64 },
    /// Plain Left mouse press on a saved text annotation in Text mode. Starts
    /// as `dragging: false` and transitions to `dragging: true` once moved past
    /// `TEXT_DRAG_THRESHOLD_LOGICAL_PX`; otherwise opens text edit on release.
    TextAnnotationPress {
        annotation_id: u64,
        press_x: f64,
        press_y: f64,
        dragging: bool,
    },
    /// Normal Left mouse button drawing a new annotation.
    DrawAnnotation,
}

impl ActivePointerDrag {
    pub fn owner_button(self) -> PointerButton {
        match self {
            Self::MiddleMoveSelection => PointerButton::Middle,
            Self::LeftSelectionGesture
            | Self::CtrlMoveAnnotation { .. }
            | Self::TextAnnotationPress { .. }
            | Self::DrawAnnotation => PointerButton::Left,
        }
    }

    pub fn shows_move_cursor(self) -> bool {
        matches!(
            self,
            Self::MiddleMoveSelection
                | Self::CtrlMoveAnnotation { .. }
                | Self::TextAnnotationPress { dragging: true, .. }
        )
    }

    pub fn should_start_text_drag(
        press_x: f64,
        press_y: f64,
        current_x: f64,
        current_y: f64,
    ) -> bool {
        if !press_x.is_finite()
            || !press_y.is_finite()
            || !current_x.is_finite()
            || !current_y.is_finite()
        {
            return false;
        }
        (current_x - press_x).hypot(current_y - press_y) >= TEXT_DRAG_THRESHOLD_LOGICAL_PX
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PointerDownContext {
    pub session_active: bool,
    pub closing: bool,
    pub export_busy: bool,
    pub confirm_dialog_visible: bool,
    pub toolbar_hit: bool,
    pub toolbar_dragging: bool,
    pub text_editor_open: bool,
    pub text_awaiting_position: bool,
    pub annotation_mode: bool,
    pub has_selection: bool,
    pub selection_hit: Option<SelectionHit>,
    pub active_tool: AnnotationTool,
    pub hit_annotation_id: Option<u64>,
    pub hit_text_id: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerDownDecision {
    Ignore,
    RepositionTextDraft,
    BeginMiddleSelectionMove,
    BeginCtrlMoveAnnotation(u64),
    BeginLeftSelectionGesture,
    BeginTextPress(u64),
    BeginNewText,
    BeginDrawAnnotation,
}

/// Resolve a pointer-down event according to the four-tier interaction priority
/// model documented at the top of this module.
pub fn resolve_pointer_down(
    button: PointerButton,
    modifiers: PointerModifiers,
    ctx: PointerDownContext,
) -> PointerDownDecision {
    // Priority 1: Toolbar, dialogs, busy overlay, and open text editor own input.
    if !ctx.session_active
        || ctx.closing
        || ctx.export_busy
        || ctx.confirm_dialog_visible
        || ctx.toolbar_hit
        || ctx.toolbar_dragging
    {
        return PointerDownDecision::Ignore;
    }
    if ctx.text_editor_open {
        if ctx.text_awaiting_position && button == PointerButton::Left {
            return PointerDownDecision::RepositionTextDraft;
        }
        return PointerDownDecision::Ignore;
    }

    // Priority 2: Middle mouse drag moves the selected screenshot region.
    if button == PointerButton::Middle {
        return if ctx.has_selection {
            PointerDownDecision::BeginMiddleSelectionMove
        } else {
            PointerDownDecision::Ignore
        };
    }

    // Only Left button participates in Priorities 3 and 4.
    if button != PointerButton::Left {
        return PointerDownDecision::Ignore;
    }

    // Priority 3: Ctrl + Left mouse drag over an annotation moves that
    // annotation. Over empty space it is a safe no-op (never moves/creates a
    // selection and never activates text editing).
    if modifiers.is_annotation_move_modifier() {
        if ctx.annotation_mode {
            if let Some(id) = ctx.hit_annotation_id {
                return PointerDownDecision::BeginCtrlMoveAnnotation(id);
            }
        }
        return PointerDownDecision::Ignore;
    }

    // Priority 4: Normal Left mouse interactions.
    if !ctx.annotation_mode {
        return PointerDownDecision::BeginLeftSelectionGesture;
    }

    match ctx.selection_hit {
        Some(SelectionHit::Outside) | Some(SelectionHit::Resize(_)) | None => {
            PointerDownDecision::BeginLeftSelectionGesture
        }
        Some(SelectionHit::Move) => {
            if ctx.active_tool == AnnotationTool::Text {
                if let Some(id) = ctx.hit_text_id {
                    PointerDownDecision::BeginTextPress(id)
                } else {
                    PointerDownDecision::BeginNewText
                }
            } else {
                PointerDownDecision::BeginDrawAnnotation
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HoverCursorContext {
    pub annotation_mode: bool,
    pub closing: bool,
    pub export_busy: bool,
    pub confirm_dialog_visible: bool,
    pub text_editor_open: bool,
    pub toolbar_hit: bool,
    pub modifiers: PointerModifiers,
    pub active_tool: AnnotationTool,
    pub hit_annotation_id: Option<u64>,
    pub hit_text_id: Option<u64>,
}

/// Report whether the canvas should show a movable-annotation cursor at the
/// current hover location.
pub fn should_show_movable_cursor(ctx: HoverCursorContext) -> bool {
    if !ctx.annotation_mode
        || ctx.closing
        || ctx.export_busy
        || ctx.confirm_dialog_visible
        || ctx.text_editor_open
        || ctx.toolbar_hit
    {
        return false;
    }
    if ctx.modifiers.is_annotation_move_modifier() {
        return ctx.hit_annotation_id.is_some();
    }
    ctx.active_tool == AnnotationTool::Text && ctx.hit_text_id.is_some()
}

/// Convert a logical-pixel hit tolerance into selected-image physical pixels
/// for the current crop scale.
pub fn image_hit_tolerance(
    logical_tolerance: f64,
    selection_logical_width: f64,
    selection_logical_height: f64,
    crop_width: u32,
    crop_height: u32,
) -> f64 {
    if !logical_tolerance.is_finite()
        || logical_tolerance <= 0.0
        || !selection_logical_width.is_finite()
        || !selection_logical_height.is_finite()
        || selection_logical_width <= 0.0
        || selection_logical_height <= 0.0
        || crop_width == 0
        || crop_height == 0
    {
        return 0.0;
    }
    let scale_x = f64::from(crop_width) / selection_logical_width;
    let scale_y = f64::from(crop_height) / selection_logical_height;
    let scale = scale_x.max(scale_y).clamp(0.5, 8.0);
    logical_tolerance * scale
}

/// Estimate visual line count for the compact 260px text editor width so the
/// `TextEdit` grows cleanly for multiline and wrapped text while staying capped.
pub fn text_editor_visual_line_count(text: &str) -> i32 {
    let lines = text
        .split('\n')
        .map(|line| {
            line.chars()
                .filter(|character| *character != '\r')
                .count()
                .div_ceil(30)
                .max(1)
        })
        .sum::<usize>();
    lines.clamp(1, 5) as i32
}

/// Compute the compact `TextEdit` viewport height. Keeps at least 42px (enough
/// for Fluent TextEdit's 24px internal vertical chrome plus a full 13px text
/// line and caret) and grows smoothly up to 114px for multiline input.
pub fn text_editor_content_height(line_count: i32) -> f64 {
    let lines = line_count.clamp(1, 5) as f64;
    (24.0 + lines * TEXT_EDITOR_LINE_HEIGHT).clamp(
        TEXT_EDITOR_MIN_CONTENT_HEIGHT,
        TEXT_EDITOR_MAX_CONTENT_HEIGHT,
    )
}

/// Compute the total compact text editor panel height matching `ui/overlay.slint`.
pub fn text_editor_panel_height(
    line_count: i32,
    has_message: bool,
    awaiting_position: bool,
) -> f64 {
    if awaiting_position {
        return TEXT_EDITOR_AWAITING_POSITION_HEIGHT;
    }
    TEXT_EDITOR_BASE_CHROME_HEIGHT
        + text_editor_content_height(line_count)
        + if has_message {
            TEXT_EDITOR_MESSAGE_HEIGHT
        } else {
            0.0
        }
}

/// Clamp the compact text editor panel inside the logical overlay viewport.
pub fn clamp_text_editor_origin(
    x: f64,
    y: f64,
    viewport_width: f64,
    viewport_height: f64,
    panel_height: f64,
) -> (f64, f64) {
    let x = if x.is_finite() { x } else { 0.0 };
    let y = if y.is_finite() { y } else { 0.0 };
    (
        x.max(0.0)
            .min((viewport_width - TEXT_EDITOR_WIDTH).max(0.0)),
        y.max(0.0).min((viewport_height - panel_height).max(0.0)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::selection::ResizeHandle;

    fn base_context() -> PointerDownContext {
        PointerDownContext {
            session_active: true,
            closing: false,
            export_busy: false,
            confirm_dialog_visible: false,
            toolbar_hit: false,
            toolbar_dragging: false,
            text_editor_open: false,
            text_awaiting_position: false,
            annotation_mode: true,
            has_selection: true,
            selection_hit: Some(SelectionHit::Move),
            active_tool: AnnotationTool::Pen,
            hit_annotation_id: None,
            hit_text_id: None,
        }
    }

    fn ctrl_modifiers() -> PointerModifiers {
        #[cfg(target_os = "macos")]
        {
            PointerModifiers {
                control: false,
                meta: true,
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            PointerModifiers {
                control: true,
                meta: false,
            }
        }
    }

    #[test]
    fn priority_1_toolbar_and_interactive_controls_block_all_canvas_gestures() {
        for button in [PointerButton::Left, PointerButton::Middle] {
            for modifiers in [PointerModifiers::default(), ctrl_modifiers()] {
                let mut toolbar = base_context();
                toolbar.toolbar_hit = true;
                toolbar.hit_annotation_id = Some(42);
                assert_eq!(
                    resolve_pointer_down(button, modifiers, toolbar),
                    PointerDownDecision::Ignore
                );

                let mut dragging_toolbar = base_context();
                dragging_toolbar.toolbar_dragging = true;
                assert_eq!(
                    resolve_pointer_down(button, modifiers, dragging_toolbar),
                    PointerDownDecision::Ignore
                );

                let mut confirm = base_context();
                confirm.confirm_dialog_visible = true;
                assert_eq!(
                    resolve_pointer_down(button, modifiers, confirm),
                    PointerDownDecision::Ignore
                );

                let mut busy = base_context();
                busy.export_busy = true;
                assert_eq!(
                    resolve_pointer_down(button, modifiers, busy),
                    PointerDownDecision::Ignore
                );

                let mut closing = base_context();
                closing.closing = true;
                assert_eq!(
                    resolve_pointer_down(button, modifiers, closing),
                    PointerDownDecision::Ignore
                );
            }
        }

        let mut text_open = base_context();
        text_open.text_editor_open = true;
        text_open.hit_annotation_id = Some(7);
        assert_eq!(
            resolve_pointer_down(
                PointerButton::Middle,
                PointerModifiers::default(),
                text_open
            ),
            PointerDownDecision::Ignore
        );
        assert_eq!(
            resolve_pointer_down(PointerButton::Left, ctrl_modifiers(), text_open),
            PointerDownDecision::Ignore
        );
        text_open.text_awaiting_position = true;
        assert_eq!(
            resolve_pointer_down(PointerButton::Left, PointerModifiers::default(), text_open),
            PointerDownDecision::RepositionTextDraft
        );
        assert_eq!(
            resolve_pointer_down(
                PointerButton::Middle,
                PointerModifiers::default(),
                text_open
            ),
            PointerDownDecision::Ignore
        );
    }

    #[test]
    fn priority_2_middle_mouse_moves_selection_even_over_annotations_or_handles() {
        let mut ctx = base_context();
        ctx.hit_annotation_id = Some(5);
        ctx.hit_text_id = Some(5);
        ctx.selection_hit = Some(SelectionHit::Resize(ResizeHandle::TopLeft));
        assert_eq!(
            resolve_pointer_down(PointerButton::Middle, PointerModifiers::default(), ctx),
            PointerDownDecision::BeginMiddleSelectionMove
        );
        assert_eq!(
            resolve_pointer_down(PointerButton::Middle, ctrl_modifiers(), ctx),
            PointerDownDecision::BeginMiddleSelectionMove
        );

        let mut no_selection = base_context();
        no_selection.has_selection = false;
        no_selection.annotation_mode = false;
        assert_eq!(
            resolve_pointer_down(
                PointerButton::Middle,
                PointerModifiers::default(),
                no_selection
            ),
            PointerDownDecision::Ignore
        );
    }

    #[test]
    fn priority_3_ctrl_left_moves_annotations_and_never_moves_or_creates_selection() {
        let mut over_annotation = base_context();
        over_annotation.active_tool = AnnotationTool::Pen;
        over_annotation.hit_annotation_id = Some(11);
        assert_eq!(
            resolve_pointer_down(PointerButton::Left, ctrl_modifiers(), over_annotation),
            PointerDownDecision::BeginCtrlMoveAnnotation(11)
        );

        // Even when in Text tool, Ctrl+Left moves immediately and never triggers text edit.
        over_annotation.active_tool = AnnotationTool::Text;
        over_annotation.hit_text_id = Some(11);
        assert_eq!(
            resolve_pointer_down(PointerButton::Left, ctrl_modifiers(), over_annotation),
            PointerDownDecision::BeginCtrlMoveAnnotation(11)
        );

        // Over empty space (inside or outside selection), Ctrl+Left is a safe no-op.
        let mut empty_inside = base_context();
        empty_inside.active_tool = AnnotationTool::Text;
        assert_eq!(
            resolve_pointer_down(PointerButton::Left, ctrl_modifiers(), empty_inside),
            PointerDownDecision::Ignore
        );
        let mut empty_outside = base_context();
        empty_outside.selection_hit = Some(SelectionHit::Outside);
        assert_eq!(
            resolve_pointer_down(PointerButton::Left, ctrl_modifiers(), empty_outside),
            PointerDownDecision::Ignore
        );
    }

    #[test]
    fn priority_4_normal_left_interactions_preserve_selection_text_and_drawing() {
        let mut outside = base_context();
        outside.selection_hit = Some(SelectionHit::Outside);
        assert_eq!(
            resolve_pointer_down(PointerButton::Left, PointerModifiers::default(), outside),
            PointerDownDecision::BeginLeftSelectionGesture
        );

        let mut handle = base_context();
        handle.selection_hit = Some(SelectionHit::Resize(ResizeHandle::BottomRight));
        assert_eq!(
            resolve_pointer_down(PointerButton::Left, PointerModifiers::default(), handle),
            PointerDownDecision::BeginLeftSelectionGesture
        );

        let mut text_existing = base_context();
        text_existing.active_tool = AnnotationTool::Text;
        text_existing.hit_text_id = Some(9);
        assert_eq!(
            resolve_pointer_down(
                PointerButton::Left,
                PointerModifiers::default(),
                text_existing
            ),
            PointerDownDecision::BeginTextPress(9)
        );

        let mut text_empty = base_context();
        text_empty.active_tool = AnnotationTool::Text;
        assert_eq!(
            resolve_pointer_down(PointerButton::Left, PointerModifiers::default(), text_empty),
            PointerDownDecision::BeginNewText
        );

        let mut drawing = base_context();
        drawing.active_tool = AnnotationTool::Arrow;
        assert_eq!(
            resolve_pointer_down(PointerButton::Left, PointerModifiers::default(), drawing),
            PointerDownDecision::BeginDrawAnnotation
        );
    }

    #[test]
    fn hover_cursor_feedback_tracks_movable_annotations_and_respects_toolbar() {
        let mut hover = HoverCursorContext {
            annotation_mode: true,
            closing: false,
            export_busy: false,
            confirm_dialog_visible: false,
            text_editor_open: false,
            toolbar_hit: false,
            modifiers: PointerModifiers::default(),
            active_tool: AnnotationTool::Pen,
            hit_annotation_id: Some(3),
            hit_text_id: Some(3),
        };
        assert!(!should_show_movable_cursor(hover));

        hover.modifiers = ctrl_modifiers();
        assert!(should_show_movable_cursor(hover));

        hover.toolbar_hit = true;
        assert!(!should_show_movable_cursor(hover));

        hover.toolbar_hit = false;
        hover.modifiers = PointerModifiers::default();
        hover.active_tool = AnnotationTool::Text;
        assert!(should_show_movable_cursor(hover));

        hover.hit_text_id = None;
        assert!(!should_show_movable_cursor(hover));
    }

    #[test]
    fn active_drag_ownership_and_text_drag_threshold_prevent_accidental_edits() {
        assert_eq!(
            ActivePointerDrag::MiddleMoveSelection.owner_button(),
            PointerButton::Middle
        );
        assert_eq!(
            ActivePointerDrag::CtrlMoveAnnotation { annotation_id: 1 }.owner_button(),
            PointerButton::Left
        );
        assert!(ActivePointerDrag::MiddleMoveSelection.shows_move_cursor());
        assert!(ActivePointerDrag::CtrlMoveAnnotation { annotation_id: 1 }.shows_move_cursor());
        assert!(!ActivePointerDrag::TextAnnotationPress {
            annotation_id: 1,
            press_x: 10.0,
            press_y: 10.0,
            dragging: false,
        }
        .shows_move_cursor());
        assert!(ActivePointerDrag::TextAnnotationPress {
            annotation_id: 1,
            press_x: 10.0,
            press_y: 10.0,
            dragging: true,
        }
        .shows_move_cursor());

        assert!(!ActivePointerDrag::should_start_text_drag(
            10.0, 10.0, 12.0, 11.0
        ));
        assert!(ActivePointerDrag::should_start_text_drag(
            10.0, 10.0, 14.0, 10.0
        ));
        assert!(ActivePointerDrag::should_start_text_drag(
            10.0, 10.0, 13.0, 13.0
        ));
    }

    #[test]
    fn compact_text_editor_keeps_usable_viewport_and_handles_turkish_and_multiline() {
        const { assert!(TEXT_EDITOR_WIDTH < 300.0) };
        // Single-line height retains >= 36px so Slint's TextEdit internal chrome
        // never collapses the editable viewport.
        let single_content = text_editor_content_height(1);
        assert!(single_content >= 36.0);
        let single_panel = text_editor_panel_height(1, false, false);
        assert!(single_panel < 90.0);
        assert_eq!(
            text_editor_panel_height(1, true, false),
            single_panel + TEXT_EDITOR_MESSAGE_HEIGHT
        );

        let turkish = "Çalışma özeti: ğüşıöç İSTANBUL";
        assert_eq!(text_editor_visual_line_count(turkish), 1);
        let multiline_turkish = "Birinci satır: çğıİöşü\nİkinci satır: ÇĞİÖŞÜ\nÜçüncü satır";
        assert_eq!(text_editor_visual_line_count(multiline_turkish), 3);
        assert!(text_editor_content_height(3) > single_content);
        assert_eq!(
            text_editor_content_height(20),
            TEXT_EDITOR_MAX_CONTENT_HEIGHT
        );

        let (x, y) = clamp_text_editor_origin(1200.0, 700.0, 1280.0, 720.0, single_panel);
        assert!(x + TEXT_EDITOR_WIDTH <= 1280.0);
        assert!(y + single_panel <= 720.0);
    }

    #[test]
    fn hit_tolerance_scales_consistently_across_dpi() {
        let t100 = image_hit_tolerance(6.0, 400.0, 300.0, 400, 300);
        let t125 = image_hit_tolerance(6.0, 400.0, 300.0, 500, 375);
        let t150 = image_hit_tolerance(6.0, 400.0, 300.0, 600, 450);
        assert!((t100 - 6.0).abs() < 1e-6);
        assert!((t125 - 7.5).abs() < 1e-6);
        assert!((t150 - 9.0).abs() < 1e-6);
    }
}
