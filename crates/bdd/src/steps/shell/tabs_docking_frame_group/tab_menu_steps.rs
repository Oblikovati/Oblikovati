// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the menu, the properties, and the close mark of a document tab (#4308).

use super::{ops, tab_driver as tabs};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use tabs::OpenTab;

const MENU_ROWS: [&str; 5] = ["Close", "Close Tabs", "Close All", "Save", "Properties"];
const GENERAL_FIELDS: [&str; 6] = [
    "File name: ",
    "Location: ",
    "Size: ",
    "Created: ",
    "Modified: ",
    "Accessed: ",
];

fn open_tab_menu(world: &mut BddWorld, tab: &OpenTab) {
    let node = tabs::tab_node(world, tab);
    world
        .right_click_at(tabs::center(&node))
        .expect("right-click the tab");
    let _ = tabs::await_control(world, "list item", "Properties");
}

#[when("the user opens the document tab's context menu")]
#[when("I open the document tab's context menu")]
fn open_first_tab_menu(world: &mut BddWorld) {
    let first = tabs::opened(world, 0);
    open_tab_menu(world, &first);
}

#[when("the user opens the second part's document tab context menu")]
#[when("I open the second part's document tab context menu")]
fn open_second_tab_menu(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    open_tab_menu(world, &second);
}

#[then("the menu offers Close, Close Tabs, Close All, Save and Properties")]
fn tab_menu_has_its_commands(world: &mut BddWorld) {
    for row in MENU_ROWS {
        let _ = tabs::await_control(world, "list item", row);
    }
}

#[then("it displays shortcuts for Close and Save")]
fn tab_menu_has_its_shortcuts(world: &mut BddWorld) {
    for (row, keys) in [("Close", "Ctrl+W"), ("Save", "Ctrl+S")] {
        let command = tabs::await_control(world, "list item", row);
        let shortcut = tabs::await_control(world, "label", keys);
        let rows = (tabs::center(&command)[1], tabs::center(&shortcut)[1]);
        assert_eq!(rows.0, rows.1, "expected {keys} in the row of {row}");
    }
}

#[when("the user dismisses the menu")]
#[when("I dismiss the menu")]
fn dismiss_tab_menu(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the document remains active")]
fn menu_is_closed_and_document_active(world: &mut BddWorld) {
    tabs::await_absent(world, "list item", "Close Tabs");
    let first = tabs::opened(world, 0);
    tabs::assert_active(world, &first);
}

#[when("the user chooses Properties from the context menu")]
#[when("I choose Properties from the context menu")]
fn choose_properties(world: &mut BddWorld) {
    tabs::click(world, "list item", "Properties");
}

#[when("the user chooses Close")]
#[when("I choose Close")]
#[when("the user choose Close")]
fn choose_close(world: &mut BddWorld) {
    // The same words close a sketch panel, where Close is a button.
    match tabs::control(world, "list item", "Close") {
        Ok(row) => tabs::click_node(world, &row),
        Err(_) => tabs::click(world, "button", "Close"),
    }
}

#[then("the properties dialog identifies the second part")]
fn properties_name_the_second_part(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    let _ = tabs::await_control(world, "label", &format!("Name: {}", second.name));
}

/// The text after a field label of the General page; "Not available" is no value.
fn general_value(world: &BddWorld, field: &str) -> Result<String, String> {
    let nodes = tabs::nodes(world);
    let value = nodes.iter().find_map(|node| node.name.strip_prefix(field));
    let known = value.filter(|value| !value.starts_with("Not ") && !value.is_empty());
    known
        .map(str::to_owned)
        .ok_or_else(|| format!("General page field {field:?}: expected a value, got {value:?}"))
}

#[then("its General page displays the file name, location, size and timestamps")]
fn general_page_has_file_facts(world: &mut BddWorld) {
    for field in GENERAL_FIELDS {
        let _ = tabs::eventually("properties dialog", || general_value(world, field));
    }
    let second = tabs::opened(world, 1);
    let file = general_value(world, "File name: ").expect("file name");
    assert!(
        second.name.starts_with(file.trim_end_matches(".opd")),
        "{file:?} names {second:?}"
    );
}

#[when("the user closes the properties dialog without making changes")]
#[when("I close the properties dialog without making changes")]
fn close_properties(world: &mut BddWorld) {
    tabs::click(world, "button", "Close");
    let second = tabs::opened(world, 1);
    tabs::await_absent(world, "label", &format!("Name: {}", second.name));
}

#[given("the second part has been saved")]
#[given("the second part is saved and has no unsaved changes")]
fn second_part_is_saved(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    let rows = ops::list_tabs(world);
    let row = rows.iter().find(|row| row.document == second.id);
    let row = row.unwrap_or_else(|| panic!("expected a tab for {second:?} in {rows:?}"));
    assert!(!row.dirty, "expected no unsaved changes in {row:?}");
}

/// Dear ImGui shows the close mark of an inactive tab only below the pointer.
fn click_close_mark(world: &mut BddWorld, tab: &OpenTab) {
    let name = format!("Close {}", tab.name);
    world.hover_widget(&name).expect("move to the close mark");
    tabs::click(world, "button", &name);
}

#[when("the user clicks the close button on the second part's document tab")]
#[when("I click the close button on the second part's document tab")]
fn close_second_tab(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    click_close_mark(world, &second);
}

#[then("the second part's tab disappears")]
fn second_tab_is_gone(world: &mut BddWorld) {
    let (name, id) = world.shell.open_documents[1].clone();
    tabs::eventually("closed document", || match tabs::live_tab(world, id) {
        Some(tab) => Err(format!("expected {tab:?} to be closed")),
        None => Ok(()),
    });
    tabs::await_absent(world, "tab", &name);
}
