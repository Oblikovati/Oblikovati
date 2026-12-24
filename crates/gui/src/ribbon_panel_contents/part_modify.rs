// SPDX-License-Identifier: GPL-2.0-only
//! The Modify panel of a part; Shell and Move Bodies have a place and a size of their own.

use super::muted::muted_command_position;
use crate::ribbon_panels::RibbonPanelOwners;
use crate::{GuiCommandState, GuiShellAction, move_body_ribbon, ribbon_key_tips, shell_ribbon};
use imgui::Ui;

const SHELL_CELL: usize = 3;
/// A large Shell takes the column of Chamfer and of the standard Shell.
const LARGE_SHELL_CELL: usize = 2;

pub(super) fn part_modify_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    owners: &mut RibbonPanelOwners<'_>,
) {
    let icons = owners.icons;
    let large_shell = shell_ribbon::large_in_main(owners.customization);
    let size = muted_command_position(ui, origin, icons, 0);
    let action = GuiShellAction::Command("Modify.Hole");
    icons.command_button(ui, "Hole", action, state, size, actions);
    if owners.hole_tip {
        ribbon_key_tips::badge(ui, "HO");
    }
    let size = muted_command_position(ui, origin, icons, 1);
    icons.command_button(
        ui,
        "Fillet",
        GuiShellAction::OpenFillet,
        state,
        size,
        actions,
    );
    let chamfer_cell = if large_shell { 4 } else { 2 };
    let size = muted_command_position(ui, origin, icons, chamfer_cell);
    icons.command_button(
        ui,
        "Chamfer",
        GuiShellAction::OpenChamfer,
        state,
        size,
        actions,
    );
    if !shell_ribbon::is_expanded(owners.customization) {
        shell_button(ui, origin, state, actions, owners, large_shell);
    }
    if move_body_ribbon::is_main(owners.customization) {
        let size = muted_command_position(ui, origin, icons, 4 + usize::from(large_shell));
        move_body_ribbon::main_button(ui, size, state, actions, owners);
    }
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
    let size = if large {
        let (position, _) = icons.appearance.cell(LARGE_SHELL_CELL);
        icons.cursor(ui, origin, position);
        icons.appearance.single_cell()
    } else {
        muted_command_position(ui, origin, icons, SHELL_CELL)
    };
    let action = GuiShellAction::OpenShellFeature;
    let toolbar = &mut *owners.quick_access;
    let right = owners.customization.builtin_draw_with_shortcut(
        ui,
        shell_ribbon::ID,
        || icons.command_button(ui, shell_ribbon::LABEL, action, state, size, actions),
        || toolbar.add_shortcut_menu_item(ui, shell_ribbon::LABEL, true, state),
    );
    toolbar.command_took_right_click |= right;
}
