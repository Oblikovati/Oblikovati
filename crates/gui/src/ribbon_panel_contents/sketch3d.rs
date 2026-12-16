// SPDX-License-Identifier: GPL-2.0-only
//! Contextual 3D Sketch ribbon panel controls (Draw and Constrain).
use super::*;
use crate::GuiSpatialSketchAction;

#[path = "sketch3d_constrain.rs"]
mod constrain;
#[path = "sketch3d_split_tooltip.rs"]
mod split_tooltip;

pub(super) use constrain::constrain_controls;

#[allow(clippy::too_many_arguments)]
fn sketch3d_cell_cmd(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    cell: usize,
    label: &str,
    action: GuiSpatialSketchAction,
    tooltip: Option<(&str, &str)>,
    actions: &mut Vec<GuiShellAction>,
) {
    let (pos, size) = icons.appearance.cell(cell);
    icons.cursor(ui, origin, pos);
    icons.command_button(
        ui,
        label,
        GuiShellAction::SpatialSketch(action),
        state,
        size,
        actions,
    );
    if let Some((title, desc)) = tooltip
        && ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED)
    {
        ui.tooltip(|| {
            tip_text(ui, title);
            ui.separator();
            tip_text(ui, desc);
        });
    }
}

pub(super) fn draw_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    sketch3d_cell_cmd(
        ui,
        origin,
        state,
        icons,
        0,
        "Line",
        GuiSpatialSketchAction::StartLine,
        None,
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
    crate::accessibility::record_last_item(
        ui,
        crate::GuiAccessibleRole::Button,
        "Arc Options",
        arc_enabled,
    );
    drop(disabled);
    if let Some(_popup) = ui.begin_popup(arc_popup) {
        if crate::accessibility::menu_item(ui, "Arc Three Point") {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::StartArcThreePoint,
            ));
        }
        if crate::accessibility::menu_item(ui, "Arc Center Point") {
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
    let (pos4, _size4) = icons.appearance.cell(4);
    let compact_size = [108.0, 20.0];
    icons.cursor(ui, origin, [pos4[0], pos4[1]]);
    icons.command_button(
        ui,
        "Point",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartPoint),
        state,
        compact_size,
        actions,
    );
    icons.cursor(ui, origin, [pos4[0], pos4[1] + 22.0]);
    icons.command_button(
        ui,
        "Curve On Face",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartCurveOnFace),
        state,
        compact_size,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Curve on Face");
            ui.separator();
            tip_text(ui, "Creates an associative 3D curve directly on a face.");
            tip_text(
                ui,
                "The curve can be associated with edges or vertices using constraints.",
            );
            tip_text(ui, "The curve is constrained to the part face.");
        });
    }
    icons.cursor(ui, origin, [pos4[0], pos4[1] + 44.0]);
    icons.command_button(
        ui,
        "Equation Curve",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartEquationCurve),
        state,
        compact_size,
        actions,
    );
    let col2_x = pos4[0] + 112.0;
    icons.cursor(ui, origin, [col2_x, pos4[1]]);
    icons.command_button(
        ui,
        "Include Geometry",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartIncludeGeometry),
        state,
        compact_size,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Include Geometry");
            ui.separator();
            ui.text(
                "Copies model edges, 2D sketch geometry, and imported wireframe data into a 3D sketch.",
            );
            ui.text("The copies are associative and may be used as paths for a 3D sweep.");
            ui.text("Similar to Project Geometry in a 2D sketch.");
        });
    }
    icons.cursor(ui, origin, [col2_x, pos4[1] + 22.0]);
    icons.command_button(
        ui,
        "Intersection Curve",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartIntersectionCurve),
        state,
        compact_size,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Intersection Curve");
            ui.separator();
            ui.text(
                "Creates a 3D sketch curve at the intersection of two faces, surfaces, or planes.",
            );
        });
    }
    icons.cursor(ui, origin, [col2_x, pos4[1] + 44.0]);
    icons.command_button(
        ui,
        "Project to Surface",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartProjectToSurface),
        state,
        compact_size,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Project to Surface");
            ui.separator();
            ui.text("Projects 2D or 3D sketch curves onto selected model faces.");
        });
    }
    let col3_x = col2_x + 112.0;
    icons.cursor(ui, origin, [col3_x, pos4[1]]);
    icons.command_button(
        ui,
        "Silhouette Curve",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::OpenSilhouetteCurve),
        state,
        compact_size,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Silhouette Curve");
            ui.separator();
            ui.text("Creates an associative 3D curve along the outer boundary of a body as determined by a direction vector.");
            ui.text("Select work planes, planar faces, edges, or axes as direction inputs.");
            ui.text("Faces in the pull direction are ignored.");
        });
    }
    icons.cursor(ui, origin, [col3_x, pos4[1] + 22.0]);
    icons.command_button(
        ui,
        "Spline",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartSpline),
        state,
        compact_size,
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
    sketch3d_cell_cmd(
        ui,
        origin,
        state,
        icons,
        0,
        "Trim",
        GuiSpatialSketchAction::StartTrim,
        Some((
            "Trim (X)",
            "Trims a 3D sketch curve to the nearest intersecting curve.",
        )),
        actions,
    );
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
            tip_text(ui, "Extend");
            ui.separator();
            tip_text(
                ui,
                "Extends a curve to the nearest intersecting curve or selected boundary geometry.",
            );
            tip_text(
                ui,
                "Pausing over a curve previews the extension and clicking applies it.",
            );
            tip_text(
                ui,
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
            tip_text(ui, "Split");
            ui.separator();
            tip_text(ui, "Splits curve entities into two or more sections.");
            tip_text(
                ui,
                "In a 3D sketch, curves split to an intersection with a face, work plane, or surface.",
            );
            split_tooltip::draw_split_tooltip_illustration(ui);
            ui.separator();
            tip_text(ui, "Press F1 for more help");
        });
    }
    let (pos3, size3) = icons.appearance.cell(3);
    icons.cursor(ui, origin, pos3);
    icons.command_button(
        ui,
        "3D Transform",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartTransform),
        state,
        size3,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("3D Transform");
            ui.separator();
            ui.text("Moves or rotates selected 3D sketch geometry using a 3D triad.");
        });
    }
}

pub(super) fn format_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let row_size = [132., 20.];
    icons.cursor(ui, origin, [0.0, 0.0]);
    icons.command_button(
        ui,
        "Construction",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::ToggleConstruction),
        state,
        row_size,
        actions,
    );
    icons.cursor(ui, origin, [0.0, 22.0]);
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
        row_size,
        actions,
    );
    drop(_highlight);
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "Point, Center Point");
            ui.separator();
            tip_text(
                ui,
                "The Point command creates a sketch point or center point according to the Center Point switch.",
            );
            tip_text(
                ui,
                "The switch also applies to points imported from Excel, and center points serve as hole locations.",
            );
            tip_text(
                ui,
                "Selecting an existing point and reversing the switch changes that point's type.",
            );
        });
    }
    icons.cursor(ui, origin, [0.0, 44.0]);
    let driven = state
        .spatial_line
        .as_ref()
        .is_some_and(|l| l.dimension.driven_mode);
    let _driven_hl = driven.then(|| ui.push_style_color(imgui::StyleColor::Button, lit));
    icons.command_button(
        ui,
        "Driven Dimension",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::ToggleDrivenDimension),
        state,
        row_size,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Driven Dimension");
            ui.separator();
            ui.text("Toggles Driven (reference) Dimension mode for 3D sketch dimensions.");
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

pub(super) fn insert_controls(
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
        "Points",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::OpenInsertPoints),
        state,
        size0,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            ui.text("Import Points");
            ui.separator();
            ui.text(
                "Imports tabular point data from an Excel spreadsheet into the active 3D sketch.",
            );
        });
    }
    let (pos1, size1) = icons.appearance.cell(1);
    icons.cursor(ui, origin, pos1);
    icons.command_button(
        ui,
        "ACAD",
        GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartInsertAcad),
        state,
        size1,
        actions,
    );
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip(|| {
            tip_text(ui, "ACAD");
            ui.separator();
            tip_text(
                ui,
                "Imports an AutoCAD DWG drawing into the active 3D sketch.",
            );
        });
    }
}

pub(super) fn tip_text(ui: &Ui, text: &str) {
    ui.text(text);
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::StaticText, text, true);
}
