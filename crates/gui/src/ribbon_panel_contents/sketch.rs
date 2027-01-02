// SPDX-License-Identifier: GPL-2.0-only
//! Sketch ribbon commands keep their existing tools across appearance layouts.
use super::*;
use crate::accessible_controls::AccessibleControls;
use crate::{projection_flyout::projection_button, ribbon_split::primary_size};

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
        return appearance_sketch::constrain(ui, origin, state, icons, actions);
    }
    for (choice, position) in CONSTRAINT_CONTROLS {
        draw_constraint_control(ui, origin, (choice, position), state, icons, actions);
    }
    draw_constraint_dimension_buttons(ui, origin, state, icons, actions);
    draw_show_constraints_toggle(ui, origin, state, icons, actions);
}

fn draw_constraint_control(
    ui: &Ui,
    origin: [f32; 2],
    (choice, position): (crate::GuiSketchConstraint, [f32; 2]),
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    icons.cursor(ui, origin, position);
    let action = GuiShellAction::ConstrainSketch(choice);
    icons.command_button(ui, choice.label(), action, state, [108., 20.], actions);
    if choice == Smooth && ui.is_item_hovered() {
        ui.tip_text(SMOOTH_TOOLTIP);
    }
}

fn draw_constraint_dimension_buttons(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    icons.cursor(ui, origin, [116., 0.]);
    let dim = GuiShellAction::Dimension(crate::GuiDimensionAction::Start);
    icons.command_button(ui, "Dimension", dim, state, [108., 20.], actions);
    icons.cursor(ui, origin, [116., 22.]);
    let auto = GuiShellAction::Command("Sketch.AutoDimension");
    icons.command_button(ui, "Auto Dimension", auto, state, [108., 20.], actions);
}

const SHOW_CONSTRAINTS_TIP: &str = "Show Constraints\nShow or hide the marks of all constraints. F8 shows them, and F9 hides them.";

fn draw_show_constraints_toggle(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    icons.cursor(ui, origin, [464., 44.]);
    let show = GuiShellAction::Command("Sketch.ShowConstraints");
    let cell = icons.cell([124., 20.]);
    let shown = state.sketch_constraints_shown;
    let toggle = (state, shown);
    crate::chrome::command_toggle_control(ui, "Show Constraints", show, toggle, actions, || {
        crate::widget_abi::toggle_button(ui, "Show Constraints", cell, shown)
    });
    if ui.is_item_hovered() {
        ui.tip_text(SHOW_CONSTRAINTS_TIP);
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
        return appearance_sketch::create(ui, origin, state, icons, actions);
    }
    draw_primary_sketch_tools(ui, origin, state, icons, actions);
    draw_extra_sketch_flyouts(ui, origin, state, icons, actions);
    draw_sketch_create_tail(ui, origin, state, icons, actions);
}

fn draw_primary_sketch_tools(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::widget_abi::cursor_position(ui, origin);
    let rect = crate::GuiSketchTool::Rectangle;
    let action = GuiShellAction::PlaceSketchTool(rect);
    let single = icons.appearance.single_cell();
    icons.command_button(ui, rect.label(), action, state, single, actions);
    draw_secondary_sketch_tools(ui, origin, state, icons, actions);
}

fn draw_secondary_sketch_tools(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (i, tool) in crate::sketch_tools::SECONDARY_SKETCH_TOOLS
        .into_iter()
        .enumerate()
    {
        let pos = [124. + (i % 2) as f32 * 116., (i / 2) as f32 * 22.];
        icons.cursor(ui, origin, pos);
        crate::sketch_flyouts::sketch_tool_flyout_button(ui, state, actions, tool, icons);
    }
}

fn draw_extra_sketch_flyouts(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    use crate::GuiSketchTool as Tool;
    for (y, tool) in [(0., Tool::Fillet), (22., Tool::Text), (44., Tool::Line)] {
        icons.cursor(ui, origin, [356., y]);
        crate::sketch_flyouts::sketch_tool_flyout_button(ui, state, actions, tool, icons);
    }
}

fn draw_sketch_create_tail(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    icons.cursor(ui, origin, [472., 0.]);
    projection_button(ui, state, primary_size([150., 20.]), icons, actions);
    icons.cursor(ui, origin, [472., 22.]);
    let poly = GuiShellAction::PlaceSketchTool(crate::GuiSketchTool::Polygon);
    icons.command_button(ui, "Polygon", poly, state, [108., 20.], actions);
    if ui.is_item_hovered() {
        ui.tip_text("Create a regular polygon (3 to 120 sides).");
    }
    icons.cursor(ui, origin, [472., 44.]);
    let slot = crate::GuiSketchTool::SlotCenterToCenter;
    crate::sketch_flyouts::sketch_tool_flyout_button(ui, state, actions, slot, icons);
}

pub(super) fn draw_start_sketch_split(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    sketch_tip: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let host = icons.appearance.single_cell();
    let size = crate::ribbon_split::primary_size(host);
    let action = GuiShellAction::ChooseSketchPlane;
    icons.command_button(ui, "Start 2D Sketch", action, state, size, actions);
    if sketch_tip {
        crate::ribbon_key_tips::badge(ui, "SK");
    }
    if crate::ribbon_split::trigger(ui, icons, "##sketch-variants", host[1]) {
        ui.open_popup("##sketch-variant-menu");
    }
    draw_start_sketch_popup(ui, state, actions);
}

fn draw_start_sketch_popup(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(_popup) = ui.popup_menu("##sketch-variant-menu") else {
        return;
    };
    let items = [
        ("Start 2D Sketch", GuiShellAction::ChooseSketchPlane),
        ("Start 3D Sketch", GuiShellAction::Command("Sketch3D.Start")),
    ];
    for (label, action) in items {
        let _disabled = ui.begin_disabled(!action.dispatchable(state));
        if crate::widget_abi::button(ui, label, [150., 24.]) {
            actions.push(action);
            ui.close_current_popup();
        }
    }
}
