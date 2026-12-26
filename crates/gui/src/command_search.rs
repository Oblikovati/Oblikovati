// SPDX-License-Identifier: GPL-2.0-only
//! Global command search popup in the application bar (#3918).
#[path = "command_search_catalog.rs"]
pub(crate) mod catalog;

use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction, icons::GuiRibbonIcons, icons::IconGlyph};
use catalog::{COMMANDS, SearchableCommand};
use imgui::{Key, Ui};

const COMMAND_SEARCH_POPUP: &str = "##command-search";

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
        let Some(_popup) = ui.popup_menu(COMMAND_SEARCH_POPUP) else {
            return;
        };
        if ui.is_key_pressed_no_repeat(Key::Escape) {
            ui.close_current_popup();
            return;
        }
        ui.plain_text("Search Commands");
        if std::mem::take(&mut self.focus_input) {
            ui.set_keyboard_focus_here();
        }
        ui.set_next_item_width(260.);
        let entered = ui
            .input_text("##command-search-input", &mut self.query)
            .hint("Type a command name...")
            .enter_returns_true(true)
            .build();
        crate::accessibility::record_input(ui, "Search Commands", &self.query, true);
        ui.separator();
        let needle = self.query.trim().to_ascii_lowercase();
        let mut first_action = None;
        let mut label_enabled = Vec::new();
        let mut label_disabled = Vec::new();
        let mut kw_enabled = Vec::new();
        let mut kw_disabled = Vec::new();
        for entry in COMMANDS
            .iter()
            .chain(crate::declarative::command_search_sketch3d::TOOLS)
        {
            // "X Parallel" also finds "XY Parallel", as the search of the catalog does.
            let label = entry.label.to_ascii_lowercase();
            let label_hit = needle.split_whitespace().all(|word| label.contains(word));
            let kw_hit = !label_hit && entry.keywords.to_ascii_lowercase().contains(&needle);
            if !label_hit && !kw_hit {
                continue;
            }
            let action = (entry.action)();
            match (label_hit, action.enabled(state)) {
                (true, true) => label_enabled.push((entry, action)),
                (true, false) if !needle.is_empty() => label_disabled.push(entry),
                (false, true) => kw_enabled.push((entry, action)),
                (false, false) if !needle.is_empty() => kw_disabled.push(entry),
                _ => {}
            }
        }
        let count =
            label_enabled.len() + label_disabled.len() + kw_enabled.len() + kw_disabled.len();
        if count > 0 {
            ui.muted_text("Commands");
        }
        let mut row_idx = 0usize;
        if draw_enabled_matches(ui, label_enabled, &mut row_idx, &mut first_action, actions) {
            return;
        }
        draw_disabled_matches(ui, label_disabled, &mut row_idx);
        if draw_enabled_matches(ui, kw_enabled, &mut row_idx, &mut first_action, actions) {
            return;
        }
        draw_disabled_matches(ui, kw_disabled, &mut row_idx);
        if count == 0 {
            ui.muted_text("No matching commands");
        } else if entered && let Some(action) = first_action {
            actions.push(action);
            ui.close_current_popup();
        }
    }
}

fn draw_enabled_matches(
    ui: &Ui,
    list: Vec<(&SearchableCommand, GuiShellAction)>,
    row_idx: &mut usize,
    first_action: &mut Option<GuiShellAction>,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    for (entry, action) in list {
        if first_action.is_none() {
            *first_action = Some(action.clone());
        }
        let row = format!(
            "{}  ({})##cmd-search-e-{}",
            entry.label, entry.category, *row_idx
        );
        *row_idx += 1;
        let clicked = ui.choice_row(&row);
        crate::accessibility::record_last_item(
            ui,
            crate::GuiAccessibleRole::ListItem,
            entry.label,
            true,
        );
        if clicked {
            actions.push(action);
            ui.close_current_popup();
            return true;
        }
    }
    false
}

fn draw_disabled_matches(ui: &Ui, list: Vec<&SearchableCommand>, row_idx: &mut usize) {
    for entry in list {
        let _disabled = ui.begin_disabled(true);
        let row = format!(
            "{}  ({})##cmd-search-d-{}",
            entry.label, entry.category, *row_idx
        );
        *row_idx += 1;
        let _ = ui.choice_row(&row);
        crate::accessibility::record_last_item(
            ui,
            crate::GuiAccessibleRole::ListItem,
            entry.label,
            false,
        );
    }
}
