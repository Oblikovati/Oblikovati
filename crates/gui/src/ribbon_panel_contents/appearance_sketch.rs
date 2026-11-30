// SPDX-License-Identifier: GPL-2.0-only
//! Sketch commands in the shared appearance grid keep their existing actions and flyouts.
use super::sketch::CONSTRAINT_CONTROLS;
use super::*;

pub(super) fn create(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    sketch_tool(
        ui,
        origin,
        state,
        icons,
        actions,
        0,
        crate::GuiSketchTool::Rectangle,
    );
    for (index, tool) in crate::sketch_tools::SECONDARY_SKETCH_TOOLS
        .into_iter()
        .enumerate()
    {
        let (position, _) = icons.appearance.flyout_cell(index + 1);
        icons.cursor(ui, origin, position);
        crate::sketch_flyouts::sketch_tool_flyout_button(ui, state, actions, tool, icons);
    }
    sketch_tool(
        ui,
        origin,
        state,
        icons,
        actions,
        7,
        crate::GuiSketchTool::Line,
    );
    let (position, size) = icons.appearance.flyout_cell(8);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(true);
    icons.button(
        ui,
        "Project Geometry",
        crate::icons::IconGlyph::ProjectGeometry,
        size,
    );
    drop(disabled);
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip_text("This command is not available in this build.");
    }
    sketch_tool(
        ui,
        origin,
        state,
        icons,
        actions,
        9,
        crate::GuiSketchTool::Fillet,
    );
    sketch_tool(
        ui,
        origin,
        state,
        icons,
        actions,
        10,
        crate::GuiSketchTool::Text,
    );
}
fn sketch_tool(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
    index: usize,
    tool: crate::GuiSketchTool,
) {
    let (position, size) = icons.appearance.flyout_cell(index);
    icons.cursor(ui, origin, position);
    if matches!(
        tool,
        crate::GuiSketchTool::Line | crate::GuiSketchTool::Fillet
    ) {
        crate::sketch_flyouts::sketch_tool_flyout_button(ui, state, actions, tool, icons);
        return;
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
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(
            ui,
            choice.label(),
            GuiShellAction::ConstrainSketch(choice),
            state,
            size,
            actions,
        );
        if choice == crate::GuiSketchConstraint::Smooth && ui.is_item_hovered() {
            ui.tooltip_text(super::sketch::SMOOTH_TOOLTIP);
        }
    }
    let (position, size) = icons.appearance.cell(CONSTRAINT_CONTROLS.len());
    icons.cursor(ui, origin, position);
    icons.command_button(
        ui,
        "Dimension",
        GuiShellAction::Dimension(crate::GuiDimensionAction::Start),
        state,
        size,
        actions,
    );
    let (position, size) = icons.appearance.cell(CONSTRAINT_CONTROLS.len() + 1);
    icons.cursor(ui, origin, position);
    let show_action = GuiShellAction::Inspect(crate::GuiInspectAction::SetConstraintsShown(
        !state.sketch_constraints_shown,
    ));
    crate::chrome::command_control(ui, "Show Constraints", show_action, state, actions, || {
        crate::widget_abi::toggle_button(
            ui,
            "Show Constraints",
            icons.cell(size),
            state.sketch_constraints_shown,
        )
    });
}

pub(super) fn modify(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, (label, action)) in [
        (
            "Move",
            GuiShellAction::SketchMove(crate::GuiSketchMoveAction::Start),
        ),
        (
            "Copy",
            GuiShellAction::SketchCopy(crate::GuiSketchCopyAction::Start),
        ),
        (
            "Rotate",
            GuiShellAction::SketchRotate(crate::GuiSketchRotateAction::Start),
        ),
        (
            "Scale",
            GuiShellAction::SketchScale(crate::GuiSketchScaleAction::Start),
        ),
        (
            "Stretch",
            GuiShellAction::SketchStretch(crate::GuiSketchStretchAction::Start),
        ),
        ("Delete", GuiShellAction::DeleteSketchSelection),
        (
            "Trim",
            GuiShellAction::SketchTrim(crate::GuiSketchTrimAction::Start),
        ),
        (
            "Extend",
            GuiShellAction::SketchExtend(crate::GuiSketchExtendAction::Start),
        ),
        (
            "Split",
            GuiShellAction::SketchSplit(crate::GuiSketchSplitAction::Start),
        ),
        (
            "Offset",
            GuiShellAction::SketchOffset(crate::GuiSketchOffsetAction::Start),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(ui, label, action, state, size, actions);
    }
}
