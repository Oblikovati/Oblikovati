// SPDX-License-Identifier: GPL-2.0-only
//! Modal error dialog for 3D Sketch Curve On Face duplicate adjoining points.
use super::line_types::GuiSpatialLineState;
use super::types::GuiSpatialSketchAction;
use crate::GuiShellAction;
use imgui::Ui;

pub(crate) const CURVE_ON_FACE_ERROR_TITLE: &str = "Create Curve on Face";

pub(crate) fn draw_curve_on_face_error(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) {
    if !line.curve_on_face.duplicate_error {
        return;
    }
    ui.open_popup(CURVE_ON_FACE_ERROR_TITLE);
    let Some(_modal) = ui
        .modal_popup_config(CURVE_ON_FACE_ERROR_TITLE)
        .always_auto_resize(true)
        .begin_popup()
    else {
        return;
    };
    ui.text("Failed to create a spline because two adjoining points were the same");
    ui.separator();
    if crate::widget_abi::button(ui, "Cancel", [80., 28.])
        || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::DismissCurveOnFaceError,
        ));
        ui.close_current_popup();
    }
}
