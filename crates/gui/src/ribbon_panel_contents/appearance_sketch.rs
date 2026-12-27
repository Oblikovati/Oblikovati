// SPDX-License-Identifier: GPL-2.0-only
//! Sketch commands in the shared appearance grid keep their existing actions and flyouts.
use super::sketch::CONSTRAINT_CONTROLS;
use super::*;
use crate::accessible_controls::AccessibleControls;

type SketchEnv<'a> = (
    &'a Ui,
    [f32; 2],
    &'a GuiCommandState,
    &'a crate::icons::GuiRibbonIcons,
);

pub(super) fn create(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    use crate::GuiSketchTool as Tool;
    let env = (ui, origin, state, icons);
    sketch_tool(env, actions, (0, Tool::Rectangle));
    draw_secondary_tools(env, actions);
    let (pos, size) = icons.appearance.flyout_cell(8);
    icons.cursor(ui, origin, pos);
    let cmd = GuiShellAction::Command("Sketch.ProjectGeometry");
    icons.command_button(ui, "Project Geometry", cmd, state, size, actions);
    for pair in [(7, Tool::Line), (9, Tool::Fillet), (10, Tool::Text)] {
        sketch_tool(env, actions, pair);
    }
}

fn draw_secondary_tools(
    (ui, origin, state, icons): SketchEnv<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, tool) in crate::sketch_tools::SECONDARY_SKETCH_TOOLS
        .into_iter()
        .enumerate()
    {
        icons.cursor(ui, origin, icons.appearance.flyout_cell(index + 1).0);
        crate::sketch_flyouts::sketch_tool_flyout_button(ui, state, actions, tool, icons);
    }
}

fn sketch_tool(
    (ui, origin, state, icons): SketchEnv<'_>,
    actions: &mut Vec<GuiShellAction>,
    (index, tool): (usize, crate::GuiSketchTool),
) {
    let (position, size) = icons.appearance.flyout_cell(index);
    icons.cursor(ui, origin, position);
    if matches!(
        tool,
        crate::GuiSketchTool::Line | crate::GuiSketchTool::Fillet
    ) {
        return crate::sketch_flyouts::sketch_tool_flyout_button(ui, state, actions, tool, icons);
    }
    let act = GuiShellAction::PlaceSketchTool(tool);
    icons.command_button(ui, tool.label(), act, state, size, actions);
}

pub(super) fn constrain(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let env = (ui, origin, state, icons);
    for (index, (choice, _)) in CONSTRAINT_CONTROLS.into_iter().enumerate() {
        draw_constraint_cell(env, index, choice, actions);
    }
    draw_constrain_tail(env, actions);
}

fn draw_constraint_cell(
    (ui, origin, state, icons): SketchEnv<'_>,
    index: usize,
    choice: crate::GuiSketchConstraint,
    actions: &mut Vec<GuiShellAction>,
) {
    let (pos, size) = icons.appearance.cell(index);
    icons.cursor(ui, origin, pos);
    let act = GuiShellAction::ConstrainSketch(choice);
    icons.command_button(ui, choice.label(), act, state, size, actions);
    if choice == crate::GuiSketchConstraint::Smooth && ui.is_item_hovered() {
        ui.tip_text(super::sketch::SMOOTH_TOOLTIP);
    }
}

fn draw_constrain_tail(
    (ui, origin, state, icons): SketchEnv<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let count = CONSTRAINT_CONTROLS.len();
    let (pos, size) = icons.appearance.cell(count);
    icons.cursor(ui, origin, pos);
    let dim = GuiShellAction::Dimension(crate::GuiDimensionAction::Start);
    icons.command_button(ui, "Dimension", dim, state, size, actions);
    let (pos, size) = icons.appearance.cell(count + 1);
    icons.cursor(ui, origin, pos);
    let show = GuiShellAction::Command("Sketch.ShowConstraints");
    let cell = icons.cell(size);
    let shown = state.sketch_constraints_shown;
    crate::chrome::command_control(ui, "Show Constraints", show, state, actions, || {
        crate::widget_abi::toggle_button(ui, "Show Constraints", cell, shown)
    });
}

const MODIFY_COMMANDS: &[(&str, GuiShellAction)] = &[
    ("Move", GuiShellAction::Command("Sketch.Move")),
    ("Copy", GuiShellAction::Command("Sketch.Copy")),
    ("Rotate", GuiShellAction::Command("Sketch.Rotate")),
    ("Scale", GuiShellAction::Command("Sketch.Scale")),
    ("Stretch", GuiShellAction::Command("Sketch.Stretch")),
    ("Delete", GuiShellAction::DeleteSketchSelection),
    ("Trim", GuiShellAction::Command("Sketch.Trim")),
    ("Extend", GuiShellAction::Command("Sketch.Extend")),
    ("Split", GuiShellAction::Command("Sketch.Split")),
    ("Offset", GuiShellAction::Command("Sketch.Offset")),
];

pub(super) fn modify(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, (label, action)) in MODIFY_COMMANDS.iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(ui, label, action.clone(), state, size, actions);
    }
}
