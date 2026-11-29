// SPDX-License-Identifier: GPL-2.0-only
//! Global command search popup in the application bar (#3918).
use crate::{GuiCommandState, GuiShellAction, icons::GuiRibbonIcons, icons::IconGlyph};
use imgui::{Key, Ui};

const COMMAND_SEARCH_POPUP: &str = "##command-search";

struct SearchableCommand {
    label: &'static str,
    category: &'static str,
    action: fn() -> GuiShellAction,
}

const COMMANDS: &[SearchableCommand] = &[
    SearchableCommand {
        label: "Extract iFeature",
        category: "Manage > Author",
        action: || GuiShellAction::ExtractIFeature(crate::GuiExtractIFeatureAction::Open),
    },
    SearchableCommand {
        label: "Insert iFeature",
        category: "3D Model > Manage > Insert",
        action: || GuiShellAction::InsertIFeature(crate::GuiInsertIFeatureAction::Open),
    },
    SearchableCommand {
        label: "Boss_round",
        category: "3D Model > Manage > Insert > Catalog",
        action: || {
            GuiShellAction::InsertIFeature(crate::GuiInsertIFeatureAction::OpenCatalog(
                "Boss_round".to_owned(),
            ))
        },
    },
    SearchableCommand {
        label: "iMate",
        category: "Manage > Author",
        action: || GuiShellAction::IMate(crate::GuiIMateAction::Open),
    },
    SearchableCommand {
        label: "Extrude",
        category: "3D Model > Create",
        action: || GuiShellAction::OpenExtrude,
    },
    SearchableCommand {
        label: "Revolve",
        category: "3D Model > Create",
        action: || GuiShellAction::Revolve(crate::GuiRevolveAction::Open),
    },
    SearchableCommand {
        label: "Sweep",
        category: "3D Model > Create",
        action: || GuiShellAction::Sweep(crate::GuiSweepAction::Open),
    },
    SearchableCommand {
        label: "Loft",
        category: "3D Model > Create",
        action: || GuiShellAction::Loft(crate::GuiLoftAction::Open),
    },
    SearchableCommand {
        label: "Hole",
        category: "3D Model > Modify",
        action: || GuiShellAction::Hole(crate::GuiHoleAction::Open),
    },
    SearchableCommand {
        label: "Fillet",
        category: "3D Model > Modify",
        action: || GuiShellAction::OpenFillet,
    },
    SearchableCommand {
        label: "Chamfer",
        category: "3D Model > Modify",
        action: || GuiShellAction::OpenChamfer,
    },
    SearchableCommand {
        label: "Shell",
        category: "3D Model > Modify",
        action: || GuiShellAction::OpenShellFeature,
    },
    SearchableCommand {
        label: "Bend Part",
        category: "3D Model > Modify",
        action: || GuiShellAction::BendPart(crate::GuiBendPartAction::Open),
    },
    SearchableCommand {
        label: "Copy Object",
        category: "3D Model > Modify",
        action: || GuiShellAction::CopyObject(crate::GuiCopyObjectAction::Open),
    },
    SearchableCommand {
        label: "Derive",
        category: "Manage > Insert",
        action: || GuiShellAction::Derive(crate::GuiDeriveAction::Open),
    },
    SearchableCommand {
        label: "Save",
        category: "File",
        action: || GuiShellAction::Save,
    },
];

/// Application-bar command search button and filterable popup.
#[derive(Default)]
pub(crate) struct CommandSearch {
    query: String,
    focus_input: bool,
    open_requested: bool,
}

impl CommandSearch {
    /// Draw the Search Commands trigger and popup inside the application bar.
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let shortcut = ui.io().key_ctrl
            && ui.io().key_shift
            && !ui.io().want_text_input
            && ui.is_key_pressed_no_repeat(Key::P);
        if shortcut {
            self.open_requested = true;
            self.focus_input = true;
            self.query.clear();
        }
        let button_width = icons.cell([24., 24.])[0];
        let right = ui.window_size()[0] - button_width - 4.;
        if right > ui.item_rect_max()[0] + 4. {
            ui.same_line_with_pos(right);
            if icons.compact_button(ui, "Search Commands", IconGlyph::Find) {
                self.open_requested = true;
                self.focus_input = true;
                self.query.clear();
            }
        }
        if std::mem::take(&mut self.open_requested) {
            ui.open_popup(COMMAND_SEARCH_POPUP);
        }
        let Some(_popup) = ui.begin_popup(COMMAND_SEARCH_POPUP) else {
            return;
        };
        ui.text("Search Commands");
        if std::mem::take(&mut self.focus_input) {
            ui.set_keyboard_focus_here();
        }
        ui.set_next_item_width(260.);
        let entered = ui
            .input_text("##command-search-input", &mut self.query)
            .hint("Type a command name...")
            .enter_returns_true(true)
            .build();
        ui.separator();
        let needle = self.query.trim().to_ascii_lowercase();
        let mut first_action = None;
        let mut count = 0usize;
        for entry in COMMANDS {
            let action = (entry.action)();
            if !action.enabled(state) {
                continue;
            }
            if !needle.is_empty() && !entry.label.to_ascii_lowercase().contains(&needle) {
                continue;
            }
            count += 1;
            if first_action.is_none() {
                first_action = Some(action.clone());
            }
            let row = format!("{}  ({})##cmd-search", entry.label, entry.category);
            if ui.selectable(&row) {
                actions.push(action);
                ui.close_current_popup();
                return;
            }
        }
        if count == 0 {
            ui.text_disabled("No matching commands");
        } else if entered && let Some(action) = first_action {
            actions.push(action);
            ui.close_current_popup();
        }
    }
}
