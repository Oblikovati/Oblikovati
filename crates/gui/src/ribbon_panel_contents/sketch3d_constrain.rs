// SPDX-License-Identifier: GPL-2.0-only
//! Contextual 3D Sketch ribbon Constrain panel controls.
use super::super::*;
use super::sketch3d::tip_text;
use crate::GuiSpatialSketchAction;
use oblikovati_model::spatial_sketch::SpatialAxis;

pub(crate) fn constrain_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let w0 = [50.0, 20.0];
    let w1 = [54.0, 20.0];
    let w2 = [64.0, 20.0];
    let w3 = [68.0, 20.0];
    let w4 = [72.0, 20.0];
    let w5 = [54.0, 20.0];
    let w6 = [54.0, 20.0];
    let (c0, c1, c2, c3, c4, c5, c6) = (0.0, 52.0, 108.0, 174.0, 244.0, 318.0, 374.0);

    icons.cursor(ui, origin, [c1, 0.0]);
    icons.command_button(
        ui,
        "Dimension",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartDimension),
        state,
        w1,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Dimension");
            ui.separator();
            tip_text(
                ui,
                "Adds length, angle, or radius dimensions to 3D sketch geometry.",
            );
        });
    }
    icons.cursor(ui, origin, [c1, 22.0]);
    icons.command_button(
        ui,
        "Coincident",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartCoincident),
        state,
        w1,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(
                ui,"Coincident");
            ui.separator();
            tip_text(
                ui,"Constrains points to other geometry in 2D and 3D sketches.");
            tip_text(
                ui,
                "In 3D sketches, constrains curve endpoints, work points, curves, and other geometry.",
            );
            tip_text(
                ui,
                "Successive curves placed with Line receive an automatic coincident constraint at their endpoints.",
            );
        });
    }
    icons.cursor(ui, origin, [c1, 44.0]);
    icons.command_button(
        ui,
        "Colinear",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartColinear),
        state,
        w1,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Colinear");
            ui.separator();
            tip_text(ui, "Causes two 3D sketch lines to lie along the same line.");
        });
    }
    icons.cursor(ui, origin, [c0, 0.0]);
    icons.command_button(
        ui,
        "Equal",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartEqual),
        state,
        w0,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Equal");
            ui.separator();
            tip_text(
                ui,
                "Constrains selected 3D sketch lines to equal length or arcs to equal radius.",
            );
        });
    }
    icons.cursor(ui, origin, [c0, 22.0]);
    icons.command_button(
        ui,
        "Fix",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartFix),
        state,
        w0,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Fix");
            ui.separator();
            tip_text(
                ui,
                "Constrains 3D sketch points, lines, or arcs to a fixed position in space.",
            );
        });
    }
    icons.cursor(ui, origin, [c0, 44.0]);
    icons.command_button(
        ui,
        "Tangent",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartTangent),
        state,
        w0,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Tangent");
            ui.separator();
            tip_text(ui, "Constrains a 3D spline tangent to a connected curve.");
        });
    }
    icons.cursor(ui, origin, [c2, 0.0]);
    icons.command_button(
        ui,
        "Parallel",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartParallel),
        state,
        w2,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Parallel");
            ui.separator();
            tip_text(ui, "Constrains selected linear geometry to lie parallel.");
            tip_text(
                ui,
                "Select sketch geometry, axes, planes, spline handles, or model geometry.",
            );
        });
    }
    icons.cursor(ui, origin, [c2, 22.0]);
    icons.command_button(
        ui,
        "X Parallel",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartParallelAxis(SpatialAxis::X)),
        state,
        w2,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Parallel with X Axis");
            ui.separator();
            tip_text(
                ui,
                "Constrains selected linear geometry parallel to the X axis.",
            );
            tip_text(ui, "Select sketch geometry or spline handles.");
        });
    }
    icons.cursor(ui, origin, [c2, 44.0]);
    icons.command_button(
        ui,
        "Perpendicular",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartPerpendicular),
        state,
        w2,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Perpendicular");
            ui.separator();
            tip_text(
                ui,
                "Constrains selected linear geometry to lie perpendicular.",
            );
        });
    }
    icons.cursor(ui, origin, [c3, 0.0]);
    icons.command_button(
        ui,
        "Show Constraints",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartShowConstraints),
        state,
        w3,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Show Constraints");
            ui.separator();
            tip_text(
                ui,
                "Displays constraint information for selected sketch geometry.",
            );
            tip_text(ui, "Constraint Visibility applies display filters.");
        });
    }
    let line = state.spatial_line.as_ref();
    let snap = line.is_none_or(|l| l.snap_object);
    let infer = line.is_none_or(|l| l.infer_constraints);
    let show = line.is_some_and(|l| l.show_constraints);
    let items = [
        (
            "Snap Object",
            GuiSpatialSketchAction::ToggleSnapObject(!snap),
            [c3, 22.0],
            w3,
        ),
        (
            "Infer Constraints",
            GuiSpatialSketchAction::ToggleInferConstraints(!infer),
            [c3, 44.0],
            w3,
        ),
        (
            "Show All Constraints",
            GuiSpatialSketchAction::ToggleShowConstraints(!show),
            [c4, 0.0],
            w4,
        ),
    ];
    for (label, action, pos, size) in items {
        icons.cursor(ui, origin, pos);
        icons.command_button(
            ui,
            label,
            GuiShellAction::SpatialSketch(action),
            state,
            size,
            actions,
        );
    }
    icons.cursor(ui, origin, [c4, 22.0]);
    icons.command_button(
        ui,
        "Y Parallel",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartParallelAxis(SpatialAxis::Y)),
        state,
        w4,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Parallel with Y Axis");
            ui.separator();
            tip_text(
                ui,
                "Constrains selected linear geometry parallel to the Y axis.",
            );
            tip_text(ui, "Select sketch geometry or spline handles.");
        });
    }
    icons.cursor(ui, origin, [c4, 44.0]);
    icons.command_button(
        ui,
        "Z Parallel",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartParallelAxis(SpatialAxis::Z)),
        state,
        w4,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Parallel with Z Axis");
            ui.separator();
            tip_text(
                ui,
                "Constrains selected linear geometry parallel to the Z axis.",
            );
            tip_text(ui, "Select sketch geometry or spline handles.");
        });
    }
    icons.cursor(ui, origin, [c5, 0.0]);
    icons.command_button(
        ui,
        "XY Parallel",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartParallelAxis(SpatialAxis::Xy)),
        state,
        w5,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Parallel with XY Plane");
            ui.separator();
            tip_text(ui, "Constrains selected geometry parallel to the XY plane.");
            tip_text(ui, "Select line, arc, or spline.");
        });
    }
    icons.cursor(ui, origin, [c5, 22.0]);
    icons.command_button(
        ui,
        "XZ Parallel",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartParallelAxis(SpatialAxis::Xz)),
        state,
        w5,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Parallel with XZ Plane");
            ui.separator();
            tip_text(ui, "Constrains selected geometry parallel to the XZ plane.");
            tip_text(ui, "Select line, arc, or spline.");
        });
    }
    icons.cursor(ui, origin, [c5, 44.0]);
    icons.command_button(
        ui,
        "YZ Parallel",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartParallelAxis(SpatialAxis::Yz)),
        state,
        w5,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Parallel with YZ Plane");
            ui.separator();
            tip_text(ui, "Constrains selected geometry parallel to the YZ plane.");
            tip_text(ui, "Select line, arc, or spline.");
        });
    }
    icons.cursor(ui, origin, [c6, 0.0]);
    icons.command_button(
        ui,
        "On Face",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartOnFace),
        state,
        w6,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "On Face");
            ui.separator();
            tip_text(
                ui,
                "Constrains 3D sketch geometry to lie on a face or plane.",
            );
            tip_text(
                ui,
                "Select point, line, arc or spline, then select a plane or face.",
            );
        });
    }
    icons.cursor(ui, origin, [c6, 22.0]);
    icons.command_button(
        ui,
        "Smooth (G2)",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartSmooth),
        state,
        w6,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(
                ui,"Smooth (G2)");
            ui.separator();
            tip_text(
                ui,
                "Creates a curvature continuous (G2) condition between a 3D spline and a connected curve.",
            );
        });
    }
}
