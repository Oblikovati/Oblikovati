// SPDX-License-Identifier: GPL-2.0-only
//! Transient overlays, modals, and context menu for 3D Sketch Line authoring.
use super::equation_curve_ui::draw_selected_line_menu;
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
    super::include_geometry_ui::draw_plus_marker(ui, line, area);
    super::intersection_curve_ui::draw_intersection_curve_ui(ui, line, area, actions);
    super::project_to_surface_ui::draw_project_to_surface_dialog(ui, line, area, actions);
    super::equation_curve_ui::draw_equation_curve_toolbar(ui, line, area, actions);
    super::bend_ui::draw_bend_palette(ui, line, area, actions);
    super::mirror_ui::draw_mirror_palette(ui, line, area, actions);
    super::silhouette_ui::draw_silhouette_dialog(ui, line, area, actions);
    super::transform_ui::draw_transform_toolbar(ui, line, area, actions);
    super::constraint_visibility_ui::draw_constraint_visibility_dialog(ui, line, actions);
    super::dimension_ui::draw_dimension_overlays(ui, line, area, actions);
    super::spline_ui::draw_spline_completion_control(ui, line, area, actions);
    let point_hud = line.point.active && line.point.coords_visible && line.dynamic_input_enabled;
    let spline_hud = line.spline.active && line.spline.dynamic_dimension_visible;
    if point_hud
        || spline_hud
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
        || !line.helix.diameter_annotations.is_empty()
    {
        draw_pick_cue_and_annotations(ui, line, area, actions);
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
    crate::accessibility::record_dialog(ui, COINCIDENT_ERROR_TITLE);
    record_hud_text(
        ui,
        "Failed to create a 3D line because the end points were coincident",
    );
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
        if line.spline.active && line.spline.dynamic_dimension_visible {
            let display = if line.spline.dynamic_dimension_text.is_empty() {
                "0.000 mm".to_owned()
            } else {
                line.spline.dynamic_dimension_text.clone()
            };
            record_hud_text(ui, &display);
            return;
        }
        if line.dynamic_dimension_visible {
            let display = if line.dynamic_dimension_text.is_empty() {
                "0.000 mm".to_owned()
            } else {
                line.dynamic_dimension_text.clone()
            };
            record_hud_text(ui, &display);
            return;
        }
        if line.dynamic_angle_visible {
            let display = if line.dynamic_angle_text.is_empty() {
                "0.0 deg".to_owned()
            } else {
                line.dynamic_angle_text.clone()
            };
            record_hud_text(ui, &display);
            return;
        }
        let lock_suffix = if line.length_locked { " [Locked]" } else { "" };
        let length_display = if line.length_text.is_empty() {
            "0.000 mm".to_owned()
        } else {
            format!("{}{lock_suffix}", line.length_text)
        };
        record_hud_text(ui, &length_display);
        crate::accessibility::record_input(ui, "Length", true);
        if let Some(tooltip) = &line.length_tooltip {
            ui.same_line();
            ui.text_disabled(tooltip);
            crate::accessibility::record_last_item(
                ui,
                crate::GuiAccessibleRole::StaticText,
                tooltip,
                true,
            );
        }
        if line.second_active {
            ui.same_line();
            let second_display = if line.second_text.is_empty() {
                "0".to_owned()
            } else {
                line.second_text.clone()
            };
            record_hud_text(ui, &second_display);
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

fn record_hud_text(ui: &Ui, text: &str) {
    ui.text(text);
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::StaticText, text, true);
}

fn draw_pick_cue_and_annotations(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let pos = [area.left + 300.0, area.top + 18.0];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::Always);
    ui.window(CUE_WINDOW).flags(overlay_flags(false)).build(|| {
        if let Some(cue) = &line.pick_cue {
            record_hud_text(ui, cue);
            if line.context_overlap_available {
                ui.same_line();
                if crate::widget_abi::button(ui, "Select Other##spatial-cue-dropdown", [92., 20.]) {
                    actions.push(GuiShellAction::SpatialSketch(
                        GuiSpatialSketchAction::OpenSelectOther,
                    ));
                }
            }
        }
        for (_, text) in &line.length_annotations {
            let _color =
                crate::widget_abi::push_style_color(ui, StyleColor::Text, [0.2, 0.85, 0.3, 1.]);
            record_hud_text(ui, text);
        }
        for (_, text, selected) in &line.bend_annotations {
            let rgba = if *selected {
                [0.20, 0.55, 1.0, 1.0]
            } else {
                [0.2, 0.85, 0.3, 1.0]
            };
            let _color = crate::widget_abi::push_style_color(ui, StyleColor::Text, rgba);
            record_hud_text(ui, text);
        }
        for (_, text, selected) in &line.helix.diameter_annotations {
            let rgba = if *selected {
                [0.20, 0.55, 1.0, 1.0]
            } else {
                [0.2, 0.85, 0.3, 1.0]
            };
            let _color = crate::widget_abi::push_style_color(ui, StyleColor::Text, rgba);
            record_hud_text(ui, text);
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
    let Some(line) = state.spatial_line.as_ref() else {
        if let Some((sketch, helix)) = state.context_helix
            && state.active_spatial_sketch == Some(sketch)
            && crate::accessibility::menu_item(ui, "Edit Helical Curve")
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::OpenEditHelicalCurve { sketch, helix },
            ));
        }
        return false;
    };
    if state.active_spatial_sketch.is_none() {
        return false;
    }
    if super::helix_ui::draw_helix_context_menu(ui, line, actions) {
        return true;
    }
    if line.selected_constraint.is_some() || line.selected_axis_constraint.is_some() {
        draw_constraint_menu_items(ui, actions);
        return true;
    }
    if line.selected_bend_annotation.is_some()
        || line.dimension.annotations.iter().any(|a| a.selected)
    {
        let _ = crate::accessibility::menu_item(ui, "Dimension Properties");
        let _ = crate::accessibility::menu_item(ui, "Edit 3D Sketch");
        if crate::accessibility::menu_item(ui, "General Dimension") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::StartDimension,
            ));
        }
        if crate::accessibility::menu_item(ui, "Finish 3D Sketch") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::Finish,
            ));
        }
        if crate::accessibility::menu_item(ui, "Delete") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::DeleteSelectedEntity,
            ));
        }
        return true;
    }
    if let Some((_, _, kind)) = line.planar_selection {
        use super::line_types::GuiSpatialPlanarSelectionKind as PK;
        if kind == PK::Dimension {
            let _ = crate::accessibility::menu_item(ui, "Dimension Properties");
        }
        let _ = crate::accessibility::menu_item(ui, "Edit Sketch");
        if kind == PK::Circle {
            let _ = crate::accessibility::menu_item(ui, "Display Curvature");
        }
        if crate::accessibility::menu_item(ui, "Include Geometry") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::StartIncludeGeometry,
            ));
        }
        if crate::accessibility::menu_item(ui, "Finish 3D Sketch") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::Finish,
            ));
        }
        return true;
    }
    if super::include_geometry_ui::draw_included_curve_context_menu(ui, line, actions) {
        return true;
    }
    if line.selected_arc.is_some() {
        draw_repeat_action(ui, line, actions);
        if crate::accessibility::menu_item_selected(
            ui,
            "Construction",
            line.selected_arc_construction,
        ) {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleSelectedArcConstruction,
            ));
        }
        draw_delete_undo_finish_items(ui, actions);
        if crate::accessibility::menu_item_selected(
            ui,
            "Display Curvature",
            line.selected_arc_curvature,
        ) {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleSelectedArcCurvature,
            ));
        }
        if line.context_overlap_available && crate::accessibility::menu_item(ui, "Select Other") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::OpenSelectOther,
            ));
        }
        draw_selected_line_menu(ui, line, actions);
        return true;
    }
    if super::spline_ui::draw_spline_context_menu(ui, line, actions, draw_selected_line_menu) {
        return true;
    }
    if super::equation_curve_ui::draw_equation_curve_context_menu(ui, line, actions) {
        return true;
    }
    if line.selected_point.is_some() {
        draw_repeat_action(ui, line, actions);
        if crate::accessibility::menu_item_selected(
            ui,
            "Center Point",
            line.selected_point_is_center,
        ) {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleSelectedPointCenterPoint,
            ));
        }
        let _ = crate::accessibility::menu_item(ui, "3D Transform");
        if crate::accessibility::menu_item(ui, "Hide All Constraints") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleShowConstraints(false),
            ));
        }
        if let Some(poly_vis) = line.selected_point_spline_polygon_visible {
            if crate::accessibility::menu_item(ui, "Activate Handle") {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ActivateSplineHandle,
                ));
            }
            if crate::accessibility::menu_item_selected(ui, "Polygon Visibility", poly_vis) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ToggleSelectedSplinePolygonVisibility,
                ));
            }
        }
        if line.context_overlap_available && crate::accessibility::menu_item(ui, "Select Other") {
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
    if crate::accessibility::menu_item_selected(ui, "Construction", line.selected_line_construction)
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleConstruction,
        ));
    }
    if line.context_overlap_available && crate::accessibility::menu_item(ui, "Select Other") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::OpenSelectOther,
        ));
    }
    draw_delete_undo_finish_items(ui, actions);
    draw_selected_line_menu(ui, line, actions);
    true
}

pub(super) fn draw_constraint_menu_items(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    if crate::accessibility::menu_item(ui, "Hide") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::HideSelectedConstraint,
        ));
    }
    if crate::accessibility::menu_item(ui, "Delete") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::DeleteSelectedEntity,
        ));
    }
    if crate::accessibility::menu_item(ui, "Show All Constraints") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleShowConstraints(true),
        ));
    }
    if crate::accessibility::menu_item(ui, "Hide All Constraints") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleShowConstraints(false),
        ));
    }
}

pub(super) fn draw_delete_undo_finish_items(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    if crate::accessibility::menu_item(ui, "Delete") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::DeleteSelectedEntity,
        ));
    }
    if crate::accessibility::menu_item(ui, "Undo") {
        actions.push(GuiShellAction::Undo);
    }
    if crate::accessibility::menu_item(ui, "Finish 3D Sketch") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::Finish,
        ));
    }
}

fn draw_repeat_action(ui: &Ui, line: &GuiSpatialLineState, actions: &mut Vec<GuiShellAction>) {
    super::include_geometry_ui::draw_repeat_action(ui, line, actions);
}
