// SPDX-License-Identifier: GPL-2.0-only
//! Viewport pointer plus marker and included-curve marking/context menu for 3D Sketch Include Geometry.
use super::line_types::{GuiSpatialLastCommand, GuiSpatialLineState};
use super::types::GuiSpatialSketchAction;
use crate::{GuiShellAction, application::document_creation::workspaces::WorkspaceArea};
use imgui::{Ui, WindowFlags};
use oblikovati_model::document_sketch::DocumentSketchId;
use oblikovati_model::sketch::SketchEntityId;

const PLUS_COLOR: [f32; 4] = [0.18, 0.90, 0.32, 1.0];
const PLUS_OFFSET: [f32; 2] = [14.0, 14.0];
const PLUS_ARM: f32 = 5.0;
const PLUS_MARGIN: f32 = 12.0;

/// Draw a green `+` marker beside the viewport pointer while Include Geometry is active.
pub(super) fn draw_plus_marker(ui: &Ui, line: &GuiSpatialLineState, area: WorkspaceArea) {
    if !line.include_geometry.active || !line.include_geometry.plus_marker {
        return;
    }
    let [cx, cy] = clamped_plus_center(ui.io().mouse_pos, area);
    draw_plus_crosshair(ui, cx, cy);
    draw_plus_badge(ui, cx, cy);
}

fn clamped_plus_center(mouse: [f32; 2], area: WorkspaceArea) -> [f32; 2] {
    let min_x = area.left + PLUS_MARGIN;
    let max_x = (area.right - PLUS_MARGIN).max(min_x);
    let min_y = area.top + PLUS_MARGIN;
    let max_y = (area.bottom - PLUS_MARGIN).max(min_y);
    [
        (mouse[0] + PLUS_OFFSET[0]).clamp(min_x, max_x),
        (mouse[1] + PLUS_OFFSET[1]).clamp(min_y, max_y),
    ]
}

fn draw_plus_crosshair(ui: &Ui, cx: f32, cy: f32) {
    let draw = ui.get_foreground_draw_list();
    draw.add_line([cx - PLUS_ARM, cy], [cx + PLUS_ARM, cy], PLUS_COLOR)
        .thickness(2.0)
        .build();
    draw.add_line([cx, cy - PLUS_ARM], [cx, cy + PLUS_ARM], PLUS_COLOR)
        .thickness(2.0)
        .build();
}

fn draw_plus_badge(ui: &Ui, cx: f32, cy: f32) {
    crate::widget_abi::window_position(ui, [cx + 6.0, cy - 8.0], imgui::Condition::Always);
    let flags = WindowFlags::NO_DECORATION
        | WindowFlags::ALWAYS_AUTO_RESIZE
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::NO_NAV
        | WindowFlags::NO_INPUTS
        | WindowFlags::NO_BACKGROUND;
    ui.window("##spatial-include-plus").flags(flags).build(|| {
        let _color = crate::widget_abi::push_style_color(ui, imgui::StyleColor::Text, PLUS_COLOR);
        ui.text("+");
    });
}

/// Draw the marking menu and context menu for a selected included curve.
/// Returns `true` when an included curve is selected and handled.
pub(super) fn draw_included_curve_context_menu(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let Some((sketch, curve)) = line.include_geometry.selected_curve else {
        return false;
    };
    draw_marking_menu_entries(ui, line, actions);
    ui.separator();
    draw_curve_context_top_entries(ui, line, actions);
    draw_curve_context_link_entries(ui, line, sketch, curve, actions);
    true
}

fn draw_marking_menu_entries(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) {
    spatial_menu(
        ui,
        "Delete",
        GuiSpatialSketchAction::DeleteSelectedEntity,
        actions,
    );
    menu_action(ui, "Undo", GuiShellAction::Undo, actions);
    draw_construction_toggle(ui, line, actions);
    spatial_menu(
        ui,
        "Finish 3D Sketch",
        GuiSpatialSketchAction::Finish,
        actions,
    );
}

fn draw_construction_toggle(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) {
    let construction = line.include_geometry.selected_curve_construction;
    if crate::accessibility::menu_item_selected(ui, "Construction", construction) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleConstruction,
        ));
    }
}

fn draw_curve_context_top_entries(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_repeat_include_entry(ui, line, actions);
    draw_placeholder_items(ui, &["Select Other...", "Copy", "Edit 3D Sketch"]);
    draw_curve_constraint_entries(ui, actions);
}

fn draw_repeat_include_entry(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) {
    if matches!(
        line.last_command,
        GuiSpatialLastCommand::IncludeGeometry | GuiSpatialLastCommand::None
    ) {
        spatial_menu(
            ui,
            "Repeat Include Geometry",
            GuiSpatialSketchAction::RepeatIncludeGeometry,
            actions,
        );
    }
}

fn draw_curve_constraint_entries(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    let delete = GuiSpatialSketchAction::DeleteSelectedConstraints;
    spatial_menu(ui, "Delete Constraints", delete, actions);
    let _ = crate::accessibility::menu_item(ui, "Insert Point");
    let show_all = GuiSpatialSketchAction::ToggleShowConstraints(true);
    spatial_menu(ui, "Show All Constraints", show_all, actions);
    let show = GuiSpatialSketchAction::StartShowConstraints;
    spatial_menu(ui, "Show Constraints", show, actions);
}

fn draw_curve_context_link_entries(
    ui: &Ui,
    line: &GuiSpatialLineState,
    sketch: DocumentSketchId,
    curve: SketchEntityId,
    actions: &mut Vec<GuiShellAction>,
) {
    let open_props = GuiSpatialSketchAction::OpenIncludedCurveProperties { sketch, curve };
    spatial_menu(ui, "Properties...", open_props, actions);
    let measure = GuiShellAction::Inspect(crate::GuiInspectAction::StartMeasure);
    menu_action(ui, "Measure", measure, actions);
    draw_break_link_item(ui, line, sketch, curve, actions);
    draw_placeholder_items(ui, &["Export Object", "Find in Browser", "Previous View"]);
    menu_action(ui, "Home View", GuiShellAction::Home, actions);
    let _ = crate::accessibility::menu_item(ui, "Help Topics");
}

fn draw_break_link_item(
    ui: &Ui,
    line: &GuiSpatialLineState,
    sketch: DocumentSketchId,
    curve: SketchEntityId,
    actions: &mut Vec<GuiShellAction>,
) {
    let can_break = !line.include_geometry.selected_curve_link_broken;
    if crate::accessibility::menu_item_enabled(ui, "Break Link", can_break) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::BreakIncludedCurveLink { sketch, curve },
        ));
    }
}

fn draw_placeholder_items(ui: &Ui, labels: &[&str]) {
    for label in labels {
        let _ = crate::accessibility::menu_item(ui, label);
    }
}

fn spatial_menu(
    ui: &Ui,
    label: &str,
    action: GuiSpatialSketchAction,
    actions: &mut Vec<GuiShellAction>,
) {
    menu_action(ui, label, GuiShellAction::SpatialSketch(action), actions);
}

fn menu_action(ui: &Ui, label: &str, action: GuiShellAction, actions: &mut Vec<GuiShellAction>) {
    if crate::accessibility::menu_item(ui, label) {
        actions.push(action);
    }
}

/// Draw the Repeat `<last command>` entry for 3D Sketch context menus.
pub(super) fn draw_repeat_action(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some((label, sketch_action)) = repeat_entry(line.last_command) else {
        return;
    };
    menu_action(
        ui,
        label,
        GuiShellAction::SpatialSketch(sketch_action),
        actions,
    );
}

fn repeat_entry(command: GuiSpatialLastCommand) -> Option<(&'static str, GuiSpatialSketchAction)> {
    use GuiSpatialLastCommand as Cmd;
    use GuiSpatialSketchAction as Act;
    Some(match command {
        Cmd::Line => ("Repeat Line", Act::RepeatLine),
        Cmd::ArcThreePoint => ("Repeat Three Point Arc", Act::RepeatArcThreePoint),
        Cmd::ArcCenterPoint => ("Repeat Center Arc", Act::RepeatArcCenterPoint),
        Cmd::Bend => ("Repeat Bend", Act::StartBend),
        Cmd::Point => ("Repeat Point", Act::RepeatPoint),
        Cmd::Mirror => ("Repeat Mirror", Act::RepeatMirror),
        Cmd::Transform => ("Repeat 3D Transform", Act::RepeatTransform),
        Cmd::IncludeGeometry => ("Repeat Include Geometry", Act::RepeatIncludeGeometry),
        Cmd::ControlVertexSpline => (
            "Repeat Control Vertex Spline",
            Act::RepeatControlVertexSpline,
        ),
        Cmd::InterpolationSpline => ("Repeat Interpolation Spline", Act::StartInterpolationSpline),
        Cmd::None => return None,
    })
}
