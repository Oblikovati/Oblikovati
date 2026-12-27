// SPDX-License-Identifier: GPL-2.0-only
//! Sketch commands in the shared appearance grid keep their existing actions and flyouts.
use super::sketch::CONSTRAINT_CONTROLS;
use super::*;
use crate::accessible_controls::AccessibleControls;

pub(super) fn create(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    use crate::GuiSketchTool as Tool;
    sketch_tool(ui, origin, state, icons, actions, (0, Tool::Rectangle));
    for (index, tool) in crate::sketch_tools::SECONDARY_SKETCH_TOOLS
        .into_iter()
        .enumerate()
    {
        icons.cursor(ui, origin, icons.appearance.flyout_cell(index + 1).0);
        crate::sketch_flyouts::sketch_tool_flyout_button(ui, state, actions, tool, icons);
    }
    let (pos, size) = icons.appearance.flyout_cell(8);
    icons.cursor(ui, origin, pos);
    icons.command_button(
        ui,
        "Project Geometry",
        GuiShellAction::Command("Sketch.ProjectGeometry"),
        state,
        size,
        actions,
    );
    for (idx, tool) in [(7, Tool::Line), (9, Tool::Fillet), (10, Tool::Text)] {
        sketch_tool(ui, origin, state, icons, actions, (idx, tool));
    }
}
fn sketch_tool(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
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
    icons.command_button(
        ui,
        tool.label(),
        GuiShellAction::PlaceSketchTool(tool),
        state,
        size,
        actions,
    );
}
pub(super) fn constrain(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, (choice, _)) in CONSTRAINT_CONTROLS.into_iter().enumerate() {
        let (pos, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, pos);
        icons.command_button(
            ui,
            choice.label(),
            GuiShellAction::ConstrainSketch(choice),
            state,
            size,
            actions,
        );
        if choice == crate::GuiSketchConstraint::Smooth && ui.is_item_hovered() {
            ui.tip_text(super::sketch::SMOOTH_TOOLTIP);
        }
    }
    draw_constrain_tail(ui, origin, state, icons, actions);
}

fn draw_constrain_tail(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (pos, size) = icons.appearance.cell(CONSTRAINT_CONTROLS.len());
    icons.cursor(ui, origin, pos);
    let dim = GuiShellAction::Dimension(crate::GuiDimensionAction::Start);
    icons.command_button(ui, "Dimension", dim, state, size, actions);
    let (pos, size) = icons.appearance.cell(CONSTRAINT_CONTROLS.len() + 1);
    icons.cursor(ui, origin, pos);
    let show = GuiShellAction::Command("Sketch.ShowConstraints");
    crate::chrome::command_control(ui, "Show Constraints", show, state, actions, || {
        crate::widget_abi::toggle_button(
            ui,
            "Show Constraints",
            icons.cell(size),
            state.sketch_constraints_shown,
        )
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
