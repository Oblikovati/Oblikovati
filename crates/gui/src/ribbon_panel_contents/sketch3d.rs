// SPDX-License-Identifier: GPL-2.0-only
//! Contextual 3D Sketch ribbon panel controls (Draw and Constrain).
use super::*;
use crate::GuiSpatialSketchAction;

pub(super) fn draw_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (pos0, size0) = icons.appearance.cell(0);
    icons.cursor(ui, origin, pos0);
    icons.command_button(
        ui,
        "Line",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartLine),
        state,
        size0,
        actions,
    );
    let (pos1, size1) = icons.appearance.cell(1);
    icons.cursor(ui, origin, pos1);
    icons.command_button(
        ui,
        "Helical Curve",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::OpenHelicalCurve),
        state,
        size1,
        actions,
    );
}

pub(super) fn constrain_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let line = state.spatial_line.as_ref();
    let snap = line.is_none_or(|l| l.snap_object);
    let infer = line.is_none_or(|l| l.infer_constraints);
    let show = line.is_some_and(|l| l.show_constraints);
    let items = [
        (
            "Snap Object",
            GuiSpatialSketchAction::ToggleSnapObject(!snap),
            [0.0, 0.0],
        ),
        (
            "Infer Constraints",
            GuiSpatialSketchAction::ToggleInferConstraints(!infer),
            [0.0, 22.0],
        ),
        (
            "Show All Constraints",
            GuiSpatialSketchAction::ToggleShowConstraints(!show),
            [0.0, 44.0],
        ),
    ];
    for (label, action, pos) in items {
        icons.cursor(ui, origin, pos);
        icons.command_button(
            ui,
            label,
            GuiShellAction::SpatialSketch(action),
            state,
            [132., 20.],
            actions,
        );
    }
}
