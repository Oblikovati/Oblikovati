// SPDX-License-Identifier: GPL-2.0-only
#[path = "command_ids_catalog.rs"]
mod catalog;

use crate::GuiShellAction;

impl GuiShellAction {
    /// Resolve a desktop command ID; example: `GuiShellAction::from_command_id("View.Home")`.
    pub fn from_command_id(id: &str) -> Option<Self> {
        catalog::resolve_command_id(id)
            .or_else(|| crate::sketch::marking_menu::action(id).map(|(_, action)| action))
    }
}
