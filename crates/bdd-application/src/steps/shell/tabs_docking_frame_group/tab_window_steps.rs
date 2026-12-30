// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the window lists, the tab strip switch, and the tab previews (#4308).

use super::{ops, tab_driver as tabs};
use crate::{
    input_platform::{PointerAction, dispatch_pointer_action},
    world::BddWorld,
};
use cucumber::{given, then, when};

const STRIP_SWITCH: &str = "Document Tabs";

fn open_view_menu(world: &mut BddWorld, button: &str) {
    tabs::click(world, "tab", "View");
    tabs::click(world, "button", button);
}

/// Set the switch of the tab strip and leave its menu open, as a person does.
fn set_tab_strip(world: &mut BddWorld, shown: bool) {
    // The switch stays in the profile, so the next scenario must not get this window.
    world.shell.isolated_profile = true;
    open_view_menu(world, "User Interface");
    let row = tabs::await_control(world, "check box", STRIP_SWITCH);
    if row.checked != shown {
        tabs::click_node(world, &row);
    }
    ops::tap_key(world, "Escape");
}

fn assert_strip_switch(world: &mut BddWorld, shown: bool) {
    open_view_menu(world, "User Interface");
    let row = tabs::await_control(world, "check box", STRIP_SWITCH);
    assert_eq!(
        row.checked, shown,
        "{STRIP_SWITCH} in the User Interface menu"
    );
    ops::tap_key(world, "Escape");
}

#[given("document tabs are visible")]
fn tabs_are_visible(world: &mut BddWorld) {
    let first = tabs::opened(world, 0);
    let _ = tabs::tab_node(world, &first);
}

#[given("document tabs are hidden")]
#[when("the user clears Document Tabs in the View tab's User Interface menu")]
#[when("I clear Document Tabs in the View tab's User Interface menu")]
fn hide_tab_strip(world: &mut BddWorld) {
    set_tab_strip(world, false);
}

#[when("the user selects Document Tabs in the same menu")]
#[when("I select Document Tabs in the same menu")]
fn show_tab_strip(world: &mut BddWorld) {
    set_tab_strip(world, true);
}

#[then("the document tab strip disappears")]
fn strip_is_gone(world: &mut BddWorld) {
    for position in 0..world.shell.open_documents.len() {
        let tab = tabs::opened(world, position);
        tabs::await_absent(world, "tab", &tab.name);
    }
}

#[then("the document tab strip reappears")]
#[then("the open documents are available as tabs")]
fn strip_is_back(world: &mut BddWorld) {
    for position in 0..world.shell.open_documents.len() {
        let tab = tabs::opened(world, position);
        tabs::assert_open(world, &tab);
    }
}

#[then("Document Tabs is unchecked in the User Interface menu")]
fn strip_switch_is_off(world: &mut BddWorld) {
    assert_strip_switch(world, false);
}

#[then("Document Tabs is checked in the User Interface menu")]
fn strip_switch_is_on(world: &mut BddWorld) {
    assert_strip_switch(world, true);
}

#[when("the user opens the Switch menu on the View tab")]
#[when("I open the Switch menu on the View tab")]
fn open_switch_menu(world: &mut BddWorld) {
    open_view_menu(world, "Switch");
}

fn assert_every_document_listed(world: &mut BddWorld) {
    for position in 0..world.shell.open_documents.len() {
        let tab = tabs::opened(world, position);
        let _ = tabs::await_control(world, "list item", &tab.name);
    }
}

#[then("the menu lists open windows and offers More Windows")]
fn switch_menu_lists_windows(world: &mut BddWorld) {
    assert_every_document_listed(world);
    let _ = tabs::await_control(world, "list item", "More Windows...");
}

#[when("the user chooses More Windows")]
#[when("I choose More Windows")]
fn choose_more_windows(world: &mut BddWorld) {
    tabs::click(world, "list item", "More Windows...");
}

#[then("a Select Window dialog displays a scrollable list of open documents")]
fn select_window_lists_documents(world: &mut BddWorld) {
    let _ = tabs::await_control(world, "dialog", "Select Window");
    assert_every_document_listed(world);
}

#[then("the dialog offers OK and cancels")]
#[then("the dialog offers OK and Cancel")]
fn dialog_has_ok_and_cancel(world: &mut BddWorld) {
    let _ = tabs::await_control(world, "button", "OK");
    let _ = tabs::await_control(world, "button", "Cancel");
}

#[given("the user opens View Switch, chooses More Windows and highlights PartTwo in Select Window")]
fn highlight_second_part(world: &mut BddWorld) {
    open_switch_menu(world);
    choose_more_windows(world);
    let second = tabs::opened(world, 1);
    tabs::click(world, "list item", &second.name);
    let row = tabs::await_control(world, "list item", &second.name);
    assert!(row.checked, "expected {second:?} to be highlighted");
}

#[then("the Select Window dialog closes")]
fn select_window_is_closed(world: &mut BddWorld) {
    tabs::await_absent(world, "dialog", "Select Window");
}

#[when("the user opens the document list at the end of the tab strip")]
#[when("I open the document list at the end of the tab strip")]
fn open_document_list(world: &mut BddWorld) {
    tabs::click(world, "button", "Documents");
}

#[then("the list contains the open part and drawing")]
fn list_has_part_and_drawing(world: &mut BddWorld) {
    assert_every_document_listed(world);
}

#[then("the active part is marked in the list")]
fn active_part_is_marked(world: &mut BddWorld) {
    let (part, drawing) = (
        tabs::opened_kind(world, "part"),
        tabs::opened_kind(world, "drawing"),
    );
    let marked = |name: &str| tabs::await_control(world, "list item", name).checked;
    assert!(marked(&part.name), "expected a mark on {part:?}");
    assert!(!marked(&drawing.name), "expected no mark on {drawing:?}");
}

#[then("the menu offers Arrange, Horizontal Tile, Vertical Tile and Restore All")]
fn list_has_arrangements(world: &mut BddWorld) {
    for row in ["Arrange", "Horizontal Tile", "Vertical Tile", "Restore All"] {
        let _ = tabs::await_control(world, "list item", row);
    }
}

#[then("the menu offers separate Close Tabs and Close All items")]
fn list_has_close_commands(world: &mut BddWorld) {
    let _ = tabs::await_control(world, "list item", "Close Tabs");
    let _ = tabs::await_control(world, "list item", "Close All");
}

#[when("the user selects the drawing from the list")]
#[when("I select the drawing from the list")]
fn choose_drawing_from_list(world: &mut BddWorld) {
    let drawing = tabs::opened_kind(world, "drawing");
    tabs::click(world, "list item", &drawing.name);
}

#[given("the Home workspace is available in the document tab strip")]
fn home_tab_is_there(world: &mut BddWorld) {
    let home = tabs::await_control(world, "tab", "Home");
    assert!(!home.checked, "expected Home behind the open document");
}

#[when("the user hovers over the Home tab")]
#[when("I hover over the Home tab")]
fn hover_home_tab(world: &mut BddWorld) {
    let home = tabs::await_control(world, "tab", "Home");
    let (ledger, place) = (&mut world.provenance, tabs::center(&home));
    dispatch_pointer_action(ledger, PointerAction::Hover, place).expect("move over the Home tab");
}

/// The picture and its caption stand above the tab strip.
pub(super) fn assert_preview_above(world: &BddWorld, label: &str, tab: &str) {
    let strip = tabs::await_control(world, "tab", tab);
    let top = strip.bounds.expect("tab bounds")[1];
    let caption = tabs::await_control(world, "label", label);
    let [_, y, _, height] = caption.bounds.expect("caption bounds");
    assert!(
        y + height <= top,
        "expected {label:?} above {tab:?}: {caption:?}, {strip:?}"
    );
}

#[then("a thumbnail of the Home workspace appears above the tab")]
fn home_picture_is_shown(world: &mut BddWorld) {
    assert_preview_above(world, "Preview of Home", "Home");
}

#[then("a Home label appears above the thumbnail")]
fn home_caption_is_shown(world: &mut BddWorld) {
    let picture = tabs::await_control(world, "label", "Preview of Home");
    let caption = tabs::await_control(world, "label", "Home");
    let (above, below) = (tabs::center(&caption)[1], tabs::center(&picture)[1]);
    assert!(
        above < below,
        "expected the caption {caption:?} above {picture:?}"
    );
}

#[then("the part remains active in the workspace")]
fn part_stays_active(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::assert_active(world, &part);
}
