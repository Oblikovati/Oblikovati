// SPDX-License-Identifier: GPL-2.0-only
//! Compact floating 3D Intersection Curve dialog and failure error modal.
use super::line_types::{GuiSpatialIntersectionSelector, GuiSpatialLineState};
use super::types::GuiSpatialSketchAction;
use crate::{
    GuiOriginPlaneKind, GuiShellAction, application::document_creation::workspaces::WorkspaceArea,
};
use imgui::{StyleColor, Ui, WindowFlags};

pub(crate) const INTERSECTION_CURVE_DIALOG_TITLE: &str = "3D Intersection Curve";
pub(crate) const INTERSECTION_CURVE_ERROR_TITLE: &str = "Create Intersection Curve";

pub(crate) fn draw_intersection_curve_ui(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let ic = &line.intersection_curve;
    if !ic.active {
        return;
    }
    if ic.error_open {
        draw_intersection_error_modal(ui, actions);
        return;
    }
    draw_intersection_definition_dialog(ui, line, area, actions);
}

fn draw_intersection_definition_dialog(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let ic = &line.intersection_curve;
    let pos = [area.left + 210.0, area.top + 84.0];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::FirstUseEver);
    let flags =
        WindowFlags::ALWAYS_AUTO_RESIZE | WindowFlags::NO_SAVED_SETTINGS | WindowFlags::NO_COLLAPSE;
    let mut open = true;
    ui.window(INTERSECTION_CURVE_DIALOG_TITLE)
        .opened(&mut open)
        .flags(flags)
        .build(|| {
            crate::accessibility::record_dialog(ui, INTERSECTION_CURVE_DIALOG_TITLE);
            ui.text("Define Intersecting Geometry");
            ui.separator();

            let sel1_active = ic.active_selector == GuiSpatialIntersectionSelector::First;
            let _sel1_color = sel1_active.then(|| {
                let active = ui.style_color(StyleColor::ButtonActive);
                crate::widget_abi::push_style_color(ui, StyleColor::Button, active)
            });
            if crate::widget_abi::button(ui, "1##spatial-intersection-1", [42., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::SetIntersectionSelector(
                        GuiSpatialIntersectionSelector::First,
                    ),
                ));
            }
            drop(_sel1_color);
            ui.same_line();
            let first_text = if ic.first_selected { "Face" } else { "" };
            ui.text(first_text);

            let sel2_active = ic.active_selector == GuiSpatialIntersectionSelector::Second;
            let _sel2_color = sel2_active.then(|| {
                let active = ui.style_color(StyleColor::ButtonActive);
                crate::widget_abi::push_style_color(ui, StyleColor::Button, active)
            });
            if crate::widget_abi::button(ui, "2##spatial-intersection-2", [42., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::SetIntersectionSelector(
                        GuiSpatialIntersectionSelector::Second,
                    ),
                ));
            }
            drop(_sel2_color);
            ui.same_line();
            let second_text = ic.second_plane.map(origin_plane_label).unwrap_or("");
            ui.text(second_text);

            ui.same_line();
            draw_intersection_illustration(ui);

            ui.separator();

            let _ok_disabled = ui.begin_disabled(!ic.can_ok);
            if crate::widget_abi::button(ui, "OK##spatial-intersection-ok", [68., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ConfirmIntersectionCurve,
                ));
            }
            drop(_ok_disabled);
            ui.same_line();
            if crate::widget_abi::button(ui, "Cancel##spatial-intersection-cancel", [68., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::CancelIntersectionCurve,
                ));
            }
            ui.same_line();
            let _ = crate::widget_abi::button(ui, "?##spatial-intersection-help", [24., 24.]);
        });
    if !open {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::CancelIntersectionCurve,
        ));
    }
}

fn draw_intersection_illustration(ui: &Ui) {
    let origin = ui.cursor_screen_pos();
    let size = [64.0_f32, 48.0_f32];
    ui.dummy(size);
    let draw = ui.get_window_draw_list();
    let p = |dx: f32, dy: f32| [origin[0] + dx, origin[1] + dy];
    draw.add_rect(origin, p(size[0], size[1]), [0.35, 0.39, 0.46, 0.85])
        .build();
    let fill_quad = |a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2], col: [f32; 4]| {
        draw.add_triangle(a, b, c, col).filled(true).build();
        draw.add_triangle(a, c, d, col).filled(true).build();
    };
    fill_quad(
        p(8.0, 28.0),
        p(42.0, 14.0),
        p(56.0, 24.0),
        p(22.0, 38.0),
        [0.48, 0.44, 0.72, 0.55],
    );
    fill_quad(
        p(18.0, 8.0),
        p(44.0, 10.0),
        p(44.0, 40.0),
        p(18.0, 38.0),
        [0.24, 0.58, 0.96, 0.42],
    );
    draw.add_line(p(20.0, 23.0), p(44.0, 27.0), [0.98, 0.88, 0.16, 1.0])
        .thickness(2.0)
        .build();
}

fn draw_intersection_error_modal(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    ui.open_popup(INTERSECTION_CURVE_ERROR_TITLE);
    let Some(_modal) = ui
        .modal_popup_config(INTERSECTION_CURVE_ERROR_TITLE)
        .always_auto_resize(true)
        .begin_popup()
    else {
        return;
    };
    let msg = "Failed to create 3D intersection curve.";
    crate::accessibility::record_dialog(ui, INTERSECTION_CURVE_ERROR_TITLE);
    ui.text(msg);
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::StaticText, msg, true);
    ui.separator();
    if crate::widget_abi::button(ui, "Edit##spatial-intersection-error-edit", [76., 26.]) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::EditIntersectionCurveError,
        ));
        ui.close_current_popup();
    }
    ui.same_line();
    if crate::widget_abi::button(ui, "Cancel##spatial-intersection-error-cancel", [76., 26.])
        || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::CancelIntersectionCurveError,
        ));
        ui.close_current_popup();
    }
}

fn origin_plane_label(kind: GuiOriginPlaneKind) -> &'static str {
    match kind {
        GuiOriginPlaneKind::Xy => "XY Plane",
        GuiOriginPlaneKind::Xz => "XZ Plane",
        GuiOriginPlaneKind::Yz => "YZ Plane",
    }
}
