// SPDX-License-Identifier: GPL-2.0-only
//! The Modify panel of a part; Shell and Move Bodies have a place and a size of their own.

use super::{move_body, shell};
use crate::ribbon_panel_contents::muted_command_position;
use crate::ribbon_panels::RibbonPanelOwners;
use crate::{GuiCommandState, GuiShellAction, ribbon_key_tips};
use imgui::Ui;

const SHELL_CELL: usize = 3;
/// A large Shell takes the column of Chamfer and of the standard Shell.
const LARGE_SHELL_CELL: usize = 2;

pub(crate) fn part_modify_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    owners: &mut RibbonPanelOwners<'_>,
) {
    let large_shell = shell::large_in_main(owners.customization);
    draw_primary_modify_buttons(ui, origin, state, actions, owners, large_shell);
    if !shell::is_expanded(owners.customization) {
        shell_button(ui, origin, state, actions, owners, large_shell);
    }
    if move_body::is_main(owners.customization) {
        let size = muted_command_position(ui, origin, owners.icons, 4 + usize::from(large_shell));
        move_body::main_button(ui, size, state, actions, owners);
    }
}

fn draw_primary_modify_buttons(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    owners: &RibbonPanelOwners<'_>,
    large_shell: bool,
) {
    let ctx = (ui, origin, state, owners.icons);
    let hole = GuiShellAction::Command("Modify.Hole");
    draw_modify_cell(ctx, (0, "Hole", hole), actions);
    if owners.tips.hole {
        ribbon_key_tips::badge(ui, "HO");
    }
    draw_modify_cell(ctx, (1, "Fillet", GuiShellAction::OpenFillet), actions);
    let cell = if large_shell { 4 } else { 2 };
    draw_modify_cell(ctx, (cell, "Chamfer", GuiShellAction::OpenChamfer), actions);
}

fn draw_modify_cell(
    (ui, origin, state, icons): (
        &Ui,
        [f32; 2],
        &GuiCommandState,
        &crate::icons::GuiRibbonIcons,
    ),
    (cell, label, action): (usize, &str, GuiShellAction),
    actions: &mut Vec<GuiShellAction>,
) {
    let size = muted_command_position(ui, origin, icons, cell);
    icons.command_button(ui, label, action, state, size, actions);
}

fn shell_button(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    owners: &mut RibbonPanelOwners<'_>,
    large: bool,
) {
    let icons = owners.icons;
    let size = shell_button_size(ui, origin, icons, large);
    let action = GuiShellAction::OpenShellFeature;
    let toolbar = &mut *owners.quick_access;
    let right = owners.customization.builtin_draw_with_shortcut(
        ui,
        shell::ID,
        || icons.command_button(ui, shell::LABEL, action, state, size, actions),
        || toolbar.add_shortcut_menu_item(ui, shell::LABEL, true, state),
    );
    toolbar.command_took_right_click |= right;
}

fn shell_button_size(
    ui: &Ui,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
    large: bool,
) -> [f32; 2] {
    if large {
        let (position, _) = icons.appearance.cell(LARGE_SHELL_CELL);
        icons.cursor(ui, origin, position);
        icons.appearance.single_cell()
    } else {
        muted_command_position(ui, origin, icons, SHELL_CELL)
    }
}
