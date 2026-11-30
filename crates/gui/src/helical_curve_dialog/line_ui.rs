// SPDX-License-Identifier: GPL-2.0-only
//! Transient overlays, modals, and context menu for 3D Sketch Line authoring.
use super::line_types::GuiSpatialLineState;
use super::types::GuiSpatialSketchAction;
use crate::{
    GuiCommandState, GuiShellAction, application::document_creation::workspaces::WorkspaceArea,
};
use imgui::{StyleColor, Ui, WindowFlags};

const COINCIDENT_ERROR_TITLE: &str = "Create Line";
const HUD_WINDOW: &str = "##spatial-line-hud";
const CANDIDATE_WINDOW: &str = "##spatial-candidate-list";
const CUE_WINDOW: &str = "##spatial-pick-cue";

pub(crate) fn draw_overlays(
    ui: &Ui,
    state: &GuiCommandState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(line) = state.spatial_line.as_ref() else {
        return;
    };
    draw_coincident_error(ui, line, actions);
    super::curve_on_face_ui::draw_curve_on_face_error(ui, line, actions);
    super::project_to_surface_ui::draw_project_to_surface_dialog(ui, line, area, actions);
    super::bend_ui::draw_bend_palette(ui, line, area, actions);
    super::mirror_ui::draw_mirror_palette(ui, line, area, actions);
    super::transform_ui::draw_transform_toolbar(ui, line, area, actions);
    super::constraint_visibility_ui::draw_constraint_visibility_dialog(ui, line, actions);
    super::dimension_ui::draw_dimension_overlays(ui, line, area, actions);
    let point_hud = line.point.active && line.point.coords_visible && line.dynamic_input_enabled;
    if point_hud
        || line.dynamic_input_visible
        || line.dynamic_dimension_visible
        || line.dynamic_angle_visible
    {
        draw_dynamic_hud(ui, line, area);
    }
    if !line.candidates.is_empty() {
        draw_candidate_list(ui, line, area, actions);
    }
    if line.pick_cue.is_some()
        || !line.length_annotations.is_empty()
        || !line.bend_annotations.is_empty()
    {
        draw_pick_cue_and_annotations(ui, line, area);
    }
}

fn draw_coincident_error(ui: &Ui, line: &GuiSpatialLineState, actions: &mut Vec<GuiShellAction>) {
    if !line.coincident_error {
        return;
    }
    ui.open_popup(COINCIDENT_ERROR_TITLE);
    let Some(_modal) = ui
        .modal_popup_config(COINCIDENT_ERROR_TITLE)
        .always_auto_resize(true)
        .begin_popup()
    else {
        return;
    };
    ui.text("Failed to create a 3D line because the end points were coincident");
    ui.separator();
    if crate::widget_abi::button(ui, "Cancel", [80., 28.])
        || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::DismissCoincidentError,
        ));
        ui.close_current_popup();
    }
}

fn draw_dynamic_hud(ui: &Ui, line: &GuiSpatialLineState, area: WorkspaceArea) {
    let point_hud = line.point.active && line.point.coords_visible && line.dynamic_input_enabled;
    let pos = [
        (area.left + 120.0)
            .max(line.hud_pixel[0] as f32 + 18.0)
            .min((area.right - 220.0).max(area.left + 20.0)),
        (area.top + 80.0)
            .max(line.hud_pixel[1] as f32 + 14.0)
            .min((area.bottom - 90.0).max(area.top + 20.0)),
    ];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::Always);
    let win = ui.window(HUD_WINDOW).flags(overlay_flags(true));
    let win = if point_hud {
        win.size_constraints([210.0, 0.0], [320.0, 200.0])
    } else {
        win
    };
    win.build(|| {
        if point_hud {
            super::point_ui::draw_point_coord_fields(ui, line);
            return;
        }
        if line.dynamic_dimension_visible {
            let display = if line.dynamic_dimension_text.is_empty() {
                "0.000 mm".to_owned()
            } else {
                line.dynamic_dimension_text.clone()
            };
            ui.text(&display);
            return;
        }
        if line.dynamic_angle_visible {
            let display = if line.dynamic_angle_text.is_empty() {
                "0.0 deg".to_owned()
            } else {
                line.dynamic_angle_text.clone()
            };
            ui.text(&display);
            return;
        }
        let lock_suffix = if line.length_locked { " [Locked]" } else { "" };
        let length_display = if line.length_text.is_empty() {
            "0.000 mm".to_owned()
        } else {
            format!("{}{lock_suffix}", line.length_text)
        };
        ui.text(&length_display);
        if let Some(tooltip) = &line.length_tooltip {
            ui.same_line();
            ui.text_disabled(tooltip);
        }
        if line.second_active {
            ui.same_line();
            let second_display = if line.second_text.is_empty() {
                "0".to_owned()
            } else {
                line.second_text.clone()
            };
            ui.text(&second_display);
        }
    });
}

fn draw_candidate_list(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let pos = [
        (area.left + 160.0).min(area.right - 220.0),
        (area.top + 120.0).min(area.bottom - 180.0),
    ];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::Always);
    ui.window(CANDIDATE_WINDOW)
        .flags(overlay_flags(false))
        .build(|| {
            for (index, candidate) in line.candidates.iter().enumerate() {
                let id = format!("{}##spatial-cand-{index}", candidate.label);
                if crate::widget_abi::button(ui, &id, [210., 24.]) {
                    actions.push(GuiShellAction::SpatialSketch(
                        GuiSpatialSketchAction::SelectCandidate(index),
                    ));
                }
            }
        });
}

fn draw_pick_cue_and_annotations(ui: &Ui, line: &GuiSpatialLineState, area: WorkspaceArea) {
    let pos = [area.left + 18.0, area.top + 18.0];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::Always);
    ui.window(CUE_WINDOW).flags(overlay_flags(true)).build(|| {
        if let Some(cue) = &line.pick_cue {
            ui.text(cue);
        }
        for (_, text) in &line.length_annotations {
            let _color =
                crate::widget_abi::push_style_color(ui, StyleColor::Text, [0.2, 0.85, 0.3, 1.]);
            ui.text(text);
        }
        for (_, text, selected) in &line.bend_annotations {
            let rgba = if *selected {
                [0.20, 0.55, 1.0, 1.0]
            } else {
                [0.2, 0.85, 0.3, 1.0]
            };
            let _color = crate::widget_abi::push_style_color(ui, StyleColor::Text, rgba);
            ui.text(text);
        }
    });
}

fn overlay_flags(no_inputs: bool) -> WindowFlags {
    let mut flags = WindowFlags::NO_DECORATION
        | WindowFlags::ALWAYS_AUTO_RESIZE
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::NO_NAV;
    if no_inputs {
        flags |= WindowFlags::NO_INPUTS;
    }
    flags
}

/// Draw 3D Sketch context menu entries inside the part canvas popup.
/// Returns `true` when the popup is exclusively handled by 3D sketch context items.
pub(crate) fn spatial_context_menu(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    if let Some((sketch, helix)) = state.context_helix
        && state.active_spatial_sketch == Some(sketch)
        && ui.menu_item("Edit Helical Curve")
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::OpenEditHelicalCurve { sketch, helix },
        ));
    }
    let Some(line) = state.spatial_line.as_ref() else {
        return false;
    };
    if state.active_spatial_sketch.is_none() {
        return false;
    }
    if line.selected_constraint.is_some() || line.selected_axis_constraint.is_some() {
        if ui.menu_item("Hide") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::HideSelectedConstraint,
            ));
        }
        if ui.menu_item("Delete") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::DeleteSelectedEntity,
            ));
        }
        if ui.menu_item("Show All Constraints") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleShowConstraints(true),
            ));
        }
        if ui.menu_item("Hide All Constraints") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleShowConstraints(false),
            ));
        }
        return true;
    }
    if line.selected_bend_annotation.is_some() {
        let _ = ui.menu_item("Dimension Properties");
        if ui.menu_item("Delete") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::DeleteSelectedEntity,
            ));
        }
        return true;
    }
    if line.selected_arc.is_some() {
        draw_repeat_action(ui, line, actions);
        if ui
            .menu_item_config("Construction")
            .selected(line.selected_arc_construction)
            .build()
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleSelectedArcConstruction,
            ));
        }
        if ui.menu_item("Delete") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::DeleteSelectedEntity,
            ));
        }
        if ui
            .menu_item_config("Display Curvature")
            .selected(line.selected_arc_curvature)
            .build()
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleSelectedArcCurvature,
            ));
        }
        if line.context_overlap_available && ui.menu_item("Select Other") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::OpenSelectOther,
            ));
        }
        draw_selected_line_menu(ui, line, actions);
        return true;
    }
    if line.selected_spline.is_some() {
        draw_repeat_action(ui, line, actions);
        if ui
            .menu_item_config("Construction")
            .selected(line.selected_spline_construction)
            .build()
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleConstruction,
            ));
        }
        if ui
            .menu_item_config("Display Curvature")
            .selected(line.selected_spline_curvature)
            .build()
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleSelectedSplineCurvature,
            ));
        }
        if ui.menu_item("Delete") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::DeleteSelectedEntity,
            ));
        }
        let _ = ui.menu_item("Convert to Interpolation");
        let _ = ui.menu_item("Insert Vertex");
        if ui
            .menu_item_config("Polygon Visibility")
            .selected(line.selected_spline_polygon_visible)
            .build()
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleSelectedSplinePolygonVisibility,
            ));
        }
        draw_selected_line_menu(ui, line, actions);
        return true;
    }
    if line.selected_point.is_some() {
        draw_repeat_action(ui, line, actions);
        if ui
            .menu_item_config("Center Point")
            .selected(line.selected_point_is_center)
            .build()
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleSelectedPointCenterPoint,
            ));
        }
        let _ = ui.menu_item("3D Transform");
        if ui.menu_item("Hide All Constraints") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleShowConstraints(false),
            ));
        }
        if let Some(poly_vis) = line.selected_point_spline_polygon_visible {
            if ui.menu_item("Activate Handle") {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ActivateSplineHandle,
                ));
            }
            if ui
                .menu_item_config("Polygon Visibility")
                .selected(poly_vis)
                .build()
            {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ToggleSelectedSplinePolygonVisibility,
                ));
            }
        }
        if line.context_overlap_available && ui.menu_item("Select Other") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::OpenSelectOther,
            ));
        }
        draw_selected_line_menu(ui, line, actions);
        return true;
    }
    if line.selected_line.is_none() {
        draw_repeat_action(ui, line, actions);
        super::point_ui::draw_generic_spatial_menu(ui, line, actions);
        return true;
    }
    draw_repeat_action(ui, line, actions);
    if ui
        .menu_item_config("Construction")
        .selected(line.selected_line_construction)
        .build()
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleConstruction,
        ));
    }
    if ui.menu_item("Delete") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::DeleteSelectedEntity,
        ));
    }
    if ui.menu_item("Finish 3D Sketch") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::Finish,
        ));
    }
    draw_selected_line_menu(ui, line, actions);
    true
}

fn draw_repeat_action(ui: &Ui, line: &GuiSpatialLineState, actions: &mut Vec<GuiShellAction>) {
    use super::line_types::GuiSpatialLastCommand;
    match line.last_command {
        GuiSpatialLastCommand::Line => {
            if ui.menu_item("Repeat Line") {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::RepeatLine,
                ));
            }
        }
        GuiSpatialLastCommand::ArcThreePoint => {
            if ui.menu_item("Repeat Three Point Arc") {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::RepeatArcThreePoint,
                ));
            }
        }
        GuiSpatialLastCommand::ArcCenterPoint => {
            if ui.menu_item("Repeat Center Arc") {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::RepeatArcCenterPoint,
                ));
            }
        }
        GuiSpatialLastCommand::Bend => {
            if ui.menu_item("Repeat Bend") {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::StartBend,
                ));
            }
        }
        GuiSpatialLastCommand::Point => {
            if ui.menu_item("Repeat Point") {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::RepeatPoint,
                ));
            }
        }
        GuiSpatialLastCommand::Mirror => {
            if ui.menu_item("Repeat Mirror") {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::RepeatMirror,
                ));
            }
        }
        GuiSpatialLastCommand::Transform if ui.menu_item("Repeat 3D Transform") => {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::RepeatTransform,
            ));
        }
        GuiSpatialLastCommand::Transform | GuiSpatialLastCommand::None => {}
    }
}

fn draw_selected_line_menu(ui: &Ui, line: &GuiSpatialLineState, actions: &mut Vec<GuiShellAction>) {
    if line.selected_entity_fixed && ui.menu_item("Remove Fix Constraints") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::RemoveFixFromSelected,
        ));
    }
    let items = [
        ("Copy", None),
        ("Edit 3D Sketch", None),
        (
            "Delete Constraints",
            Some(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::DeleteSelectedConstraints,
            )),
        ),
        (
            "Show All Constraints",
            Some(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleShowConstraints(true),
            )),
        ),
        (
            "Show Constraints",
            Some(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::StartShowConstraints,
            )),
        ),
        ("Properties", None),
        (
            "Measure",
            Some(GuiShellAction::Inspect(
                crate::GuiInspectAction::StartMeasure,
            )),
        ),
        ("Export Object", None),
        ("Find in Browser", None),
        ("Previous View", None),
        ("Home View", Some(GuiShellAction::Home)),
        ("Help Topics", None),
    ];
    for (label, action) in items {
        if ui.menu_item(label)
            && let Some(act) = action
        {
            actions.push(act);
        }
    }
}
