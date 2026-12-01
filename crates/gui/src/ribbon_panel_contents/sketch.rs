// SPDX-License-Identifier: GPL-2.0-only
//! Sketch ribbon commands keep their existing tools across appearance layouts.
use super::*;

use crate::GuiSketchConstraint::{
    Coincident, Collinear, Concentric, Equal, Fix, Horizontal, Parallel, Perpendicular, Smooth,
    Symmetric, Tangent, Vertical,
};
pub(super) const CONSTRAINT_CONTROLS: [(crate::GuiSketchConstraint, [f32; 2]); 12] = [
    (Horizontal, [0.0, 0.0]),
    (Vertical, [0.0, 22.0]),
    (Coincident, [0.0, 44.0]),
    (Fix, [116.0, 44.0]),
    (Parallel, [232.0, 0.0]),
    (Perpendicular, [232.0, 22.0]),
    (Collinear, [232.0, 44.0]),
    (Equal, [348.0, 0.0]),
    (Concentric, [348.0, 22.0]),
    (Tangent, [348.0, 44.0]),
    (Symmetric, [464.0, 0.0]),
    (Smooth, [464.0, 22.0]),
];
pub(super) const SMOOTH_TOOLTIP: &str = "Smooth (G2)\nCreates a curvature-continuous (G2) condition between a spline and another curve.";
pub(super) fn sketch_constraint_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    if icons.appearance != crate::ribbon_command_layout::RibbonAppearance::Normal {
        appearance_sketch::constrain(ui, origin, state, icons, actions);
        return;
    }
    for (choice, position) in CONSTRAINT_CONTROLS {
        icons.cursor(ui, origin, position);
        icons.command_button(
            ui,
            choice.label(),
            GuiShellAction::ConstrainSketch(choice),
            state,
            [108., 20.],
            actions,
        );
        if choice == Smooth && ui.is_item_hovered() {
            ui.tooltip_text(SMOOTH_TOOLTIP);
        }
    }
    icons.cursor(ui, origin, [116., 0.]);
    icons.command_button(
        ui,
        "Dimension",
        GuiShellAction::Dimension(crate::GuiDimensionAction::Start),
        state,
        [108., 20.],
        actions,
    );
    icons.cursor(ui, origin, [116., 22.]);
    icons.command_button(
        ui,
        "Auto Dimension",
        GuiShellAction::Dimension(crate::GuiDimensionAction::AutoDimension(
            crate::GuiAutoDimensionAction::Start,
        )),
        state,
        [108., 20.],
        actions,
    );
    icons.cursor(ui, origin, [464., 44.]);
    let show_action = GuiShellAction::Inspect(crate::GuiInspectAction::SetConstraintsShown(
        !state.sketch_constraints_shown,
    ));
    crate::chrome::command_control(ui, "Show Constraints", show_action, state, actions, || {
        crate::widget_abi::toggle_button(
            ui,
            "Show Constraints",
            icons.cell([124., 20.]),
            state.sketch_constraints_shown,
        )
    });
    if ui.is_item_hovered() {
        ui.tooltip_text("Show Constraints (F8 / F9)\nToggle visibility of sketch relation glyphs.");
    }
}
pub(super) fn sketch_create_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    if icons.appearance != crate::ribbon_command_layout::RibbonAppearance::Normal {
        appearance_sketch::create(ui, origin, state, icons, actions);
        return;
    }
    crate::widget_abi::cursor_position(ui, origin);
    let rectangle = crate::GuiSketchTool::Rectangle;
    icons.command_button(
        ui,
        rectangle.label(),
        GuiShellAction::PlaceSketchTool(rectangle),
        state,
        icons.appearance.single_cell(),
        actions,
    );
    let secondary = crate::sketch_tools::SECONDARY_SKETCH_TOOLS;
    for (index, tool) in secondary.into_iter().enumerate() {
        icons.cursor(
            ui,
            origin,
            [124. + (index % 2) as f32 * 116., (index / 2) as f32 * 22.],
        );
        crate::sketch_flyouts::sketch_tool_flyout_button(ui, state, actions, tool, icons);
    }
    icons.cursor(ui, origin, [356., 0.]);
    crate::sketch_flyouts::sketch_tool_flyout_button(
        ui,
        state,
        actions,
        crate::GuiSketchTool::Fillet,
        icons,
    );
    icons.cursor(ui, origin, [356., 22.]);
    icons.command_button(
        ui,
        "Text",
        GuiShellAction::PlaceSketchTool(crate::GuiSketchTool::Text),
        state,
        [108., 20.],
        actions,
    );
    icons.cursor(ui, origin, [356., 44.]);
    crate::sketch_flyouts::sketch_tool_flyout_button(
        ui,
        state,
        actions,
        crate::GuiSketchTool::Line,
        icons,
    );
    icons.cursor(ui, origin, [472., 0.]);
    crate::sketch::project_geometry::projection_flyout(ui, state, icons, [150., 20.], actions);
    icons.cursor(ui, origin, [472., 22.]);
    icons.command_button(
        ui,
        "Polygon",
        GuiShellAction::PlaceSketchTool(crate::GuiSketchTool::Polygon),
        state,
        [108., 20.],
        actions,
    );
    if ui.is_item_hovered() {
        ui.tooltip_text("Create a regular polygon (3 to 120 sides).");
        if state
            .sketch_polygon
            .as_ref()
            .is_some_and(|p| p.dialog_visible && !p.has_center)
        {
            actions.push(GuiShellAction::SketchPolygon(
                crate::GuiSketchPolygonAction::NoteRibbonTooltip,
            ));
        }
    }
    icons.cursor(ui, origin, [472., 44.]);
    crate::sketch_flyouts::sketch_tool_flyout_button(
        ui,
        state,
        actions,
        crate::GuiSketchTool::SlotCenterToCenter,
        icons,
    );
}
pub(super) fn sketch_insert_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    muted_icon_commands(
        ui,
        origin,
        icons,
        &[("Image", Some(crate::icons::IconGlyph::InsertImage))],
        false,
    );
    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    icons.command_button(
        ui,
        "Points",
        GuiShellAction::SketchPointsImport(crate::GuiSketchPointsImportAction::Open),
        state,
        size,
        actions,
    );
    if ui.is_item_hovered() {
        ui.tooltip_text(
            "Import Points\nCreates sketch points, lines, or a spline from a spreadsheet.",
        );
    }
}

pub(super) fn draw_start_sketch_split(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let host = icons.appearance.single_cell();
    icons.command_button(
        ui,
        "Start 2D Sketch",
        GuiShellAction::ChooseSketchPlane,
        state,
        crate::ribbon_split::primary_size(host),
        actions,
    );
    if crate::ribbon_split::trigger(ui, icons, "##sketch-variants", host[1]) {
        ui.open_popup("##sketch-variant-menu");
    }
    let Some(_popup) = ui.begin_popup("##sketch-variant-menu") else {
        return;
    };
    let items = [
        ("Start 2D Sketch", GuiShellAction::ChooseSketchPlane),
        (
            "Start 3D Sketch",
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::Start),
        ),
    ];
    for (label, action) in items {
        let disabled = ui.begin_disabled(!action.dispatchable(state));
        if crate::widget_abi::button(ui, label, [150., 24.]) {
            actions.push(action);
            ui.close_current_popup();
        }
        drop(disabled);
    }
}
