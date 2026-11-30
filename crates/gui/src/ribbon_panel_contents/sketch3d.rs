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
    let primary_arc = crate::ribbon_split::primary_size(size1);
    icons.command_button(
        ui,
        "Arc",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartArcThreePoint),
        state,
        primary_arc,
        actions,
    );
    let arc_popup = "##sketch3d-arc-flyout";
    let arc_enabled = GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartArcThreePoint)
        .dispatchable(state);
    let disabled = ui.begin_disabled(!arc_enabled);
    if crate::ribbon_split::trigger(ui, icons, arc_popup, size1[1]) && arc_enabled {
        ui.open_popup(arc_popup);
    }
    drop(disabled);
    if let Some(_popup) = ui.begin_popup(arc_popup) {
        if ui.menu_item("Arc Three Point") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::StartArcThreePoint,
            ));
        }
        if ui.menu_item("Arc Center Point") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::StartArcCenterPoint,
            ));
        }
    }
    let (pos2, size2) = icons.appearance.cell(2);
    icons.cursor(ui, origin, pos2);
    icons.command_button(
        ui,
        "Bend",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartBend),
        state,
        size2,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Bend");
            ui.separator();
            ui.text("Places tangent corner fillets on 3D lines.");
            ui.text("Equal constrains radii of successively placed bends of the same radius.");
        });
    }
    let (pos3, size3) = icons.appearance.cell(3);
    icons.cursor(ui, origin, pos3);
    icons.command_button(
        ui,
        "Helical Curve",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::OpenHelicalCurve),
        state,
        size3,
        actions,
    );
    let (pos4, size4) = icons.appearance.cell(4);
    icons.cursor(ui, origin, pos4);
    icons.command_button(
        ui,
        "Point",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartPoint),
        state,
        size4,
        actions,
    );
}

pub(super) fn modify_controls(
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
        "Trim",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartTrim),
        state,
        size0,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Trim (X)");
            ui.separator();
            ui.text("Trims a 3D sketch curve to the nearest intersecting curve.");
        });
    }
    let (pos1, size1) = icons.appearance.cell(1);
    icons.cursor(ui, origin, pos1);
    icons.command_button(
        ui,
        "Extend",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartExtend),
        state,
        size1,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Extend");
            ui.separator();
            ui.text(
                "Extends a curve to the nearest intersecting curve or selected boundary geometry.",
            );
            ui.text("Pausing over a curve previews the extension and clicking applies it.");
            ui.text(
                "Creates a coincident constraint between the extended endpoint and boundary curve.",
            );
        });
    }
    let (pos2, size2) = icons.appearance.cell(2);
    icons.cursor(ui, origin, pos2);
    icons.command_button(
        ui,
        "Split",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartSplit),
        state,
        size2,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Split");
            ui.separator();
            ui.text("Splits curve entities into two or more sections.");
            ui.text(
                "In a 3D sketch, curves split to an intersection with a face, work plane, or surface.",
            );
            draw_split_tooltip_illustration(ui);
            ui.separator();
            ui.text("Press F1 for more help");
        });
    }
}

fn draw_split_tooltip_illustration(ui: &Ui) {
    let origin = ui.cursor_screen_pos();
    let width = 220.0_f32;
    let height = 64.0_f32;
    let draw_list = ui.get_window_draw_list();
    let p = |dx: f32, dy: f32| [origin[0] + dx, origin[1] + dy];
    let bg = [0.96, 0.97, 0.98, 1.0];
    let border = [0.76, 0.80, 0.85, 1.0];
    let slate = [0.22, 0.28, 0.36, 1.0];
    let yellow_wire = [0.92, 0.76, 0.14, 1.0];
    let red_curve = [0.90, 0.16, 0.16, 1.0];
    let highlight_ring = [1.0, 0.86, 0.18, 1.0];
    draw_list
        .add_rect(p(0.0, 0.0), p(width, height), bg)
        .filled(true)
        .build();
    draw_list
        .add_rect(p(0.0, 0.0), p(width, height), border)
        .thickness(1.0)
        .build();
    // Wireframe plane/surface geometry (slate frame and yellow contour traces).
    draw_list
        .add_polyline(
            vec![
                p(52.0, 10.0),
                p(168.0, 10.0),
                p(188.0, 54.0),
                p(32.0, 54.0),
                p(52.0, 10.0),
            ],
            slate,
        )
        .thickness(1.5)
        .build();
    draw_list
        .add_line(p(110.0, 10.0), p(110.0, 54.0), yellow_wire)
        .thickness(1.8)
        .build();
    draw_list
        .add_line(p(42.0, 32.0), p(178.0, 32.0), yellow_wire)
        .thickness(1.5)
        .build();
    // Red 3D curve crossing the wireframe geometry at the split intersection.
    draw_list
        .add_line(p(18.0, 48.0), p(110.0, 32.0), red_curve)
        .thickness(2.6)
        .build();
    draw_list
        .add_line(p(110.0, 32.0), p(202.0, 16.0), red_curve)
        .thickness(2.6)
        .build();
    // Highlighted split point marker at the intersection.
    draw_list
        .add_circle(p(110.0, 32.0), 6.0, highlight_ring)
        .filled(true)
        .build();
    draw_list
        .add_circle(p(110.0, 32.0), 6.0, slate)
        .thickness(1.4)
        .build();
    draw_list
        .add_circle(p(110.0, 32.0), 2.5, red_curve)
        .filled(true)
        .build();
    ui.dummy([width, height]);
}

pub(super) fn constrain_controls(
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
        "Coincident",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartCoincident),
        state,
        size0,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Coincident");
            ui.separator();
            ui.text("Constrains points to other geometry in 2D and 3D sketches.");
            ui.text(
                "In 3D sketches, constrains curve endpoints, work points, curves, and other geometry.",
            );
            ui.text(
                "Successive curves placed with Line receive an automatic coincident constraint at their endpoints.",
            );
        });
    }
    let (pos1, size1) = icons.appearance.cell(1);
    icons.cursor(ui, origin, pos1);
    icons.command_button(
        ui,
        "Colinear",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartColinear),
        state,
        size1,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Colinear");
            ui.separator();
            ui.text("Causes two 3D sketch lines to lie along the same line.");
        });
    }
    let (pos2, size2) = icons.appearance.cell(2);
    icons.cursor(ui, origin, pos2);
    icons.command_button(
        ui,
        "Equal",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartEqual),
        state,
        size2,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Equal");
            ui.separator();
            ui.text("Constrains selected 3D sketch lines to equal length or arcs to equal radius.");
        });
    }
    let (pos3, size3) = icons.appearance.cell(3);
    icons.cursor(ui, origin, pos3);
    icons.command_button(
        ui,
        "Fix",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartFix),
        state,
        size3,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Fix");
            ui.separator();
            ui.text("Constrains 3D sketch points, lines, or arcs to a fixed position in space.");
        });
    }
    let (pos4, size4) = icons.appearance.cell(4);
    icons.cursor(ui, origin, pos4);
    icons.command_button(
        ui,
        "Parallel",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartParallel),
        state,
        size4,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Parallel");
            ui.separator();
            ui.text("Constrains selected linear geometry to lie parallel.");
            ui.text("Select sketch geometry, axes, planes, spline handles, or model geometry.");
        });
    }
    let (pos5, size5) = icons.appearance.cell(5);
    icons.cursor(ui, origin, pos5);
    icons.command_button(
        ui,
        "Perpendicular",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartPerpendicular),
        state,
        size5,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Perpendicular");
            ui.separator();
            ui.text("Constrains selected linear geometry to lie perpendicular.");
        });
    }
    let (pos6, size6) = icons.appearance.cell(6);
    icons.cursor(ui, origin, pos6);
    icons.command_button(
        ui,
        "Tangent",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartTangent),
        state,
        size6,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Tangent");
            ui.separator();
            ui.text("Constrains a 3D spline tangent to a connected curve.");
        });
    }
    let (pos7, size7) = icons.appearance.cell(7);
    icons.cursor(ui, origin, pos7);
    icons.command_button(
        ui,
        "Show Constraints",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartShowConstraints),
        state,
        size7,
        actions,
    );
    let (pos8, _) = icons.appearance.cell(8);
    let col_x = pos8[0];
    let line = state.spatial_line.as_ref();
    let snap = line.is_none_or(|l| l.snap_object);
    let infer = line.is_none_or(|l| l.infer_constraints);
    let show = line.is_some_and(|l| l.show_constraints);
    let items = [
        (
            "Snap Object",
            GuiSpatialSketchAction::ToggleSnapObject(!snap),
            [col_x, 0.0],
        ),
        (
            "Infer Constraints",
            GuiSpatialSketchAction::ToggleInferConstraints(!infer),
            [col_x, 22.0],
        ),
        (
            "Show All Constraints",
            GuiSpatialSketchAction::ToggleShowConstraints(!show),
            [col_x, 44.0],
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

pub(super) fn format_controls(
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
        "Construction",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::ToggleConstruction),
        state,
        size0,
        actions,
    );
    let (pos1, size1) = icons.appearance.cell(1);
    icons.cursor(ui, origin, pos1);
    let active = state
        .spatial_line
        .as_ref()
        .is_some_and(|l| l.point.center_point_mode);
    let lit = ui.style_color(imgui::StyleColor::ButtonActive);
    let _highlight = active.then(|| ui.push_style_color(imgui::StyleColor::Button, lit));
    icons.command_button(
        ui,
        "Center Point",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::ToggleCenterPointMode),
        state,
        size1,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Point, Center Point");
            ui.separator();
            ui.text(
                "The Point command creates a sketch point or center point according to the Center Point switch.",
            );
            ui.text(
                "The switch also applies to points imported from Excel, and center points serve as hole locations.",
            );
            ui.text("Selecting an existing point and reversing the switch changes that point's type.");
        });
    }
}

pub(super) fn pattern_controls(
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
        "Mirror",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartMirror),
        state,
        size0,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Mirror");
            ui.separator();
            ui.text("Mirrors selected 3D sketch geometry across a selected plane.");
        });
    }
}
