// SPDX-License-Identifier: GPL-2.0-only
//! Read-only `commands.list` projection from the active document ribbon (#4213).
use oblikovati_api::{
    types::RibbonKey,
    wire::{CommandInfo, ListCommandsResult},
};

pub(crate) fn list(key: RibbonKey) -> ListCommandsResult {
    let ribbon = crate::ribbon::list(key.clone());
    let mut commands = Vec::new();
    for tab in ribbon.tabs.unwrap_or_default() {
        for panel in tab.panels.unwrap_or_default() {
            for control in panel.controls.unwrap_or_default() {
                commands.push(CommandInfo {
                    id: control.command_id,
                    display_name: control.display_name,
                    ribbon: key.clone(),
                    tab: tab.name.clone(),
                    category: panel.name.clone(),
                    icon: control.icon,
                    button_style: control.button_style,
                    ..Default::default()
                });
            }
        }
    }
    ListCommandsResult {
        commands: Some(commands),
    }
}
