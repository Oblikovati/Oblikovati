// SPDX-License-Identifier: GPL-2.0-only
//! The 2D Sketch Circular Pattern dockable tool window and range warning modal.
use crate::declarative::view_models::sketch::GuiSketchPatternBoundaryMode as SketchPatternBoundaryMode;
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId as SketchEntityId};

pub(crate) const CIRCULAR_PATTERN_WINDOW_TITLE: &str = "Circular Pattern###sketch-circular-pattern";
const RANGE_WARNING_POPUP: &str = "Invalid Expression";
const INVALID_TEXT: [f32; 4] = [0.95, 0.2, 0.2, 1.0];

/// Active pick target inside the 2D Sketch Circular Pattern dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchCircularPatternStage {
    Geometry,
    Axis,
    Boundary,
    BasePoint,
    Suppress,
}

/// Live status of the 2D Sketch Circular Pattern tool mirrored into GUI state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchCircularPatternStatus {
    pub stage: GuiSketchCircularPatternStage,
    pub editing_pattern: Option<SketchEntityId>,
    pub selection_count: usize,
    pub has_axis: bool,
    pub count_text: String,
    pub count_invalid: bool,
    pub angle_text: String,
    pub angle_invalid: bool,
    pub reverse: bool,
    pub associative: bool,
    pub fitted: bool,
    pub symmetric: bool,
    pub expanded: bool,
    pub has_boundary: bool,
    pub boundary_mode: SketchPatternBoundaryMode,
    pub has_base_point: bool,
    pub ok_enabled: bool,
    pub range_warning: Option<String>,
    pub suppressed_indices: Vec<u32>,
    pub excluded_indices: Vec<u32>,
    pub preview_occurrence_count: usize,
    pub direction_arrow_count: usize,
}

/// Control the current 2D Sketch Circular Pattern command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchCircularPatternAction {
    Start,
    Edit {
        sketch: DocumentSketchId,
        pattern: SketchEntityId,
    },
    SelectBrowserEntry {
        sketch: DocumentSketchId,
        pattern: SketchEntityId,
    },
    SelectGeometry,
    SelectAxis,
    SetCount(String),
    SetAngle(String),
    ToggleReverse,
    SetAssociative(bool),
    SetFitted(bool),
    SetSymmetric(bool),
    ToggleExpanded,
    SelectSuppress,
    SelectBoundary,
    SetBoundaryMode(SketchPatternBoundaryMode),
    SelectBasePoint,
    DismissRangeWarning,
    Ok,
    Cancel,
}

pub(crate) fn panel(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    dock: &crate::external_dock_window::ExternalDockWindow,
) {
    if !dock.is_open() {
        return;
    }
    let Some(status) = state.sketch_circular_pattern.as_ref() else {
        range_warning_dialog(ui, None, actions);
        return;
    };
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        CIRCULAR_PATTERN_WINDOW_TITLE,
        [40., 160.],
        [330., 460.],
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(
        ui,
        CIRCULAR_PATTERN_WINDOW_TITLE,
        &mut open,
    )
    .build(|| {
        draw_body(ui, status, actions);
    });
    range_warning_dialog(ui, Some(status), actions);
    if !open {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::Cancel,
        ));
    }
}

fn draw_body(ui: &Ui, status: &GuiSketchCircularPatternStatus, actions: &mut Vec<GuiShellAction>) {
    ui.text(stage_caption(status.stage));
    draw_pick_buttons(ui, status, actions);
    draw_count_and_angle(ui, status, actions);
    draw_footer(ui, status, actions);
    ui.same_line();
    draw_expand_button(ui, status, actions);
    if status.expanded {
        ui.separator();
        draw_expanded_options(ui, status, actions);
    }
}

fn stage_caption(stage: GuiSketchCircularPatternStage) -> &'static str {
    match stage {
        GuiSketchCircularPatternStage::Geometry => "Select geometry to pattern",
        GuiSketchCircularPatternStage::Axis => "Select rotation center (Axis)",
        GuiSketchCircularPatternStage::Boundary => "Select boundary region",
        GuiSketchCircularPatternStage::BasePoint => "Select occurrence base point",
        GuiSketchCircularPatternStage::Suppress => "Click occurrences to suppress or restore",
    }
}

fn draw_pick_buttons(
    ui: &Ui,
    status: &GuiSketchCircularPatternStatus,
    actions: &mut Vec<GuiShellAction>,
) {
    let geom_label = if status.selection_count > 0 {
        format!("Geometry ({})", status.selection_count)
    } else {
        "Geometry".to_string()
    };
    if ui.button(&geom_label) {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::SelectGeometry,
        ));
    }
    ui.same_line();
    let axis_label = if status.has_axis { "Axis*" } else { "Axis" };
    if ui.button(axis_label) {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::SelectAxis,
        ));
    }
}

fn draw_count_and_angle(
    ui: &Ui,
    status: &GuiSketchCircularPatternStatus,
    actions: &mut Vec<GuiShellAction>,
) {
    let inputs_disabled = ui.begin_disabled(!status.has_axis);
    ui.text("Count");
    ui.same_line();
    let _red_count = status
        .count_invalid
        .then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT));
    let mut count = status.count_text.clone();
    ui.set_next_item_width(120.);
    if ui
        .input_text("##circular-pattern-count", &mut count)
        .build()
    {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::SetCount(count),
        ));
    }
    drop(_red_count);

    ui.text("Angle");
    ui.same_line();
    let _red_angle = status
        .angle_invalid
        .then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT));
    let mut angle = status.angle_text.clone();
    ui.set_next_item_width(120.);
    if ui
        .input_text("##circular-pattern-angle", &mut angle)
        .build()
    {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::SetAngle(angle),
        ));
    }
    drop(_red_angle);

    let mut reverse = status.reverse;
    if ui.checkbox("Reverse", &mut reverse) {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::ToggleReverse,
        ));
    }
    drop(inputs_disabled);
}

fn draw_expand_button(
    ui: &Ui,
    status: &GuiSketchCircularPatternStatus,
    actions: &mut Vec<GuiShellAction>,
) {
    let label = if status.expanded { "<<" } else { ">>" };
    if ui.button(label) {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::ToggleExpanded,
        ));
    }
}

fn draw_expanded_options(
    ui: &Ui,
    status: &GuiSketchCircularPatternStatus,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut associative = status.associative;
    if ui.checkbox("Associative", &mut associative) {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::SetAssociative(associative),
        ));
    }
    let mut fitted = status.fitted;
    if ui.checkbox("Fitted", &mut fitted) {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::SetFitted(fitted),
        ));
    }
    let mut symmetric = status.symmetric;
    if ui.checkbox("Symmetric", &mut symmetric) {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::SetSymmetric(symmetric),
        ));
    }
    let suppress_disabled = ui.begin_disabled(!status.has_axis);
    if ui.button("Suppress") {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::SelectSuppress,
        ));
    }
    drop(suppress_disabled);
    ui.same_line();
    let boundary_label = if status.has_boundary {
        "Boundary*"
    } else {
        "Boundary"
    };
    if ui.button(boundary_label) {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::SelectBoundary,
        ));
    }
    let boundary_disabled = ui.begin_disabled(!status.has_boundary);
    draw_boundary_mode_radio(
        ui,
        "Include Geometry",
        SketchPatternBoundaryMode::Geometry,
        status.boundary_mode,
        actions,
    );
    draw_boundary_mode_radio(
        ui,
        "Include Centroids",
        SketchPatternBoundaryMode::Centroids,
        status.boundary_mode,
        actions,
    );
    draw_boundary_mode_radio(
        ui,
        "Include using occurrence base points",
        SketchPatternBoundaryMode::BasePoint,
        status.boundary_mode,
        actions,
    );
    let base_disabled = ui.begin_disabled(
        !status.has_boundary || status.boundary_mode != SketchPatternBoundaryMode::BasePoint,
    );
    let base_label = if status.has_base_point {
        "Base Point*"
    } else {
        "Base Point"
    };
    if ui.button(base_label) {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::SelectBasePoint,
        ));
    }
    drop(base_disabled);
    drop(boundary_disabled);
}

fn draw_boundary_mode_radio(
    ui: &Ui,
    label: &str,
    mode: SketchPatternBoundaryMode,
    current: SketchPatternBoundaryMode,
    actions: &mut Vec<GuiShellAction>,
) {
    if ui.radio_button_bool(label, current == mode) && current != mode {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::SetBoundaryMode(mode),
        ));
    }
}

fn draw_footer(
    ui: &Ui,
    status: &GuiSketchCircularPatternStatus,
    actions: &mut Vec<GuiShellAction>,
) {
    let ok_disabled = ui.begin_disabled(!status.ok_enabled);
    if ui.button("OK") {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::Ok,
        ));
    }
    drop(ok_disabled);
    ui.same_line();
    if ui.button("Cancel")
        || (ui.is_window_focused() && ui.is_key_pressed_no_repeat(imgui::Key::Escape))
    {
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::Cancel,
        ));
    }
}

fn range_warning_dialog(
    ui: &Ui,
    status: Option<&GuiSketchCircularPatternStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let message = status.and_then(|s| s.range_warning.as_deref());
    if message.is_some() {
        ui.open_popup(RANGE_WARNING_POPUP);
    }
    let Some(_popup) = ui.begin_modal_popup(RANGE_WARNING_POPUP) else {
        return;
    };
    let Some(text) = message else {
        ui.close_current_popup();
        return;
    };
    ui.text_wrapped(text);
    ui.spacing();
    if ui.button("OK") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchCircularPattern(
            GuiSketchCircularPatternAction::DismissRangeWarning,
        ));
    }
}
