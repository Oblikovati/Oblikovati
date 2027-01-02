// SPDX-License-Identifier: GPL-2.0-only
//! The buttons above the tables, and the undo of an edit.

use crate::steps::shell::live_controls;
use crate::world::BddWorld;
use cucumber::{then, when};

const PURGE: &str = "Purge Unused Parameters";

#[when("the user opens the list of the unused parameters")]
fn open_purge(world: &mut BddWorld) {
    live_controls::click(world, "button", "Purge Unused...");
    let _ = live_controls::await_control(world, "dialog", PURGE);
}

#[then(expr = "the list of the unused parameters offers {string}")]
fn purge_rows(world: &mut BddWorld, wanted: String) {
    for name in wanted.split(", ") {
        let row = live_controls::await_control(world, "check box", name);
        assert!(row.checked, "{name}: expected a mark, got {row:?}");
    }
}

#[then(expr = "the list of the unused parameters does not offer {string}")]
fn no_purge_row(world: &mut BddWorld, name: String) {
    live_controls::await_absent(world, "check box", &name);
}

#[when(expr = "the user removes the mark of {string} and purges the parameters")]
fn purge(world: &mut BddWorld, kept: String) {
    live_controls::click(world, "check box", &kept);
    live_controls::click(world, "button", "OK");
    live_controls::await_absent(world, "dialog", PURGE);
}

#[when(expr = "the user selects {string} for all values")]
fn set_all_values(world: &mut BddWorld, size: String) {
    live_controls::click(world, "list item", "Set All Values");
    live_controls::click_menu_row(world, &size);
}

#[when("the user undoes the last parameter edit")]
fn undo(world: &mut BddWorld) {
    live_controls::click(world, "button", "Undo");
}

#[when("the user redoes the parameter edit")]
fn redo(world: &mut BddWorld) {
    live_controls::click(world, "button", "Redo");
}

#[when("the user presses Escape in the Parameters window")]
fn escape(world: &mut BddWorld) {
    world.tap_key("Escape").expect("press Escape");
}

#[then("the Parameters window stays open")]
fn stays_open(world: &mut BddWorld) {
    live_controls::await_absent(world, "dialog", PURGE);
    let _ = live_controls::await_control(world, "text", "Keyword");
}

#[then("the Parameters window is closed")]
fn is_closed(world: &mut BddWorld) {
    live_controls::await_absent(world, "text", "Keyword");
}
