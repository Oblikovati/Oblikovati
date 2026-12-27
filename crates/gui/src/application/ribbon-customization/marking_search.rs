// SPDX-License-Identifier: GPL-2.0-only
//! Find commands in the selected profile and stage their assignments.
use super::{LOCATIONS, replace_slot};
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_api::wire::MarkingMenuView;

pub(super) fn editor(
    ui: &Ui,
    query: &mut String,
    menu: &mut MarkingMenuView,
    commands: &[(&str, &str)],
) -> bool {
    draw_search_input(ui, query);
    ui.plain_text("All Commands");
    let mut popup_open = false;
    ui.child_window("##marking-command-results")
        .size([255., 100.])
        .border(true)
        .build(|| popup_open = draw_search_results(ui, query, menu, commands));
    popup_open
}

fn draw_search_input(ui: &Ui, query: &mut String) {
    ui.plain_text("Search command");
    ui.set_next_item_width(190.);
    ui.input_text("##marking-search", query)
        .hint("Type keyword")
        .build();
    ui.tell_field("Search command", query);
    ui.same_line();
    if ui.small_push_button("Clear##marking-search-clear") {
        query.clear();
    }
}

fn draw_search_results(
    ui: &Ui,
    query: &str,
    menu: &mut MarkingMenuView,
    commands: &[(&str, &str)],
) -> bool {
    let mut results = matching(commands, query).peekable();
    if results.peek().is_none() {
        ui.muted_text("No matching commands");
    }
    let mut popup_open = false;
    for (id, name) in results {
        popup_open |= command_row(ui, menu, id, name);
    }
    popup_open
}

fn matching<'a>(
    commands: &'a [(&'a str, &'a str)],
    query: &str,
) -> impl Iterator<Item = (&'a str, &'a str)> + use<'a> {
    let keyword = query.trim().to_lowercase();
    commands
        .iter()
        .copied()
        .filter(move |(_, name)| name.to_lowercase().contains(&keyword))
}

fn command_row(ui: &Ui, menu: &mut MarkingMenuView, id: &str, name: &str) -> bool {
    let _command = ui.push_id(id);
    if ui.choice_row(name) {
        ui.open_popup("##marking-command-location");
    }
    let Some(_popup) = ui.popup_menu("##marking-command-location") else {
        return false;
    };
    for (slot, label) in LOCATIONS.into_iter().enumerate() {
        if ui.menu_row(format!("Assign to {label}")) {
            replace_slot(menu, slot as u8, id);
        }
    }
    if ui.menu_row("Add to overflow") {
        menu.overflow.get_or_insert_default().push(id.into());
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_uses_case_insensitive_names_and_clearing_restores_the_catalog() {
        let commands = [
            ("arc.center", "Center Point Arc"),
            ("arc.three", "Three Point Arc"),
            ("line", "Line"),
        ];
        assert_eq!(
            matching(&commands, "  POINT arc ").collect::<Vec<_>>(),
            commands[..2]
        );
        assert_eq!(matching(&commands, "").collect::<Vec<_>>(), commands);
        assert!(matching(&commands, "unknown").next().is_none());
    }
}
