// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the Home tab beside the document tabs (#4308).

use super::{tab_driver as tabs, tab_sketch_steps as sketches};
use crate::world::BddWorld;
use cucumber::{given, then, when};

fn assert_home_in_front(world: &BddWorld) {
    tabs::eventually("Home tab", || {
        let home = tabs::control(world, "tab", "Home")?;
        let front = home.checked.then_some(());
        front.ok_or_else(|| "expected the Home tab in front".to_owned())
    });
}

pub(super) fn show_home(world: &mut BddWorld) {
    tabs::click(world, "tab", "Home");
    assert_home_in_front(world);
}

#[given("Home is active")]
fn home_is_active(world: &mut BddWorld) {
    show_home(world);
}

#[then("the Home workspace becomes active")]
#[then("the Home workspace becomes active again")]
#[then("the Home workspace remains active")]
fn home_is_in_front(world: &mut BddWorld) {
    assert_home_in_front(world);
}

#[when("the user chooses Home from the View tab's Switch menu")]
fn choose_home_from_switch(world: &mut BddWorld) {
    tabs::click(world, "tab", "View");
    tabs::click(world, "button", "Switch");
    tabs::click(world, "list item", "Home");
}

#[then("the Home workspace displays its recent documents")]
#[then("the Home workspace and its recent documents are displayed")]
fn home_shows_recent(world: &mut BddWorld) {
    assert_home_in_front(world);
    let part = tabs::opened_kind(world, "part");
    tabs::eventually("recent documents", || {
        let nodes = tabs::nodes(world);
        let named = nodes.iter().filter(|node| node.name.contains(&part.name));
        let row = named.into_iter().find(|node| node.role != "tab");
        row.map(|_| ())
            .ok_or_else(|| format!("expected {part:?} in the recent list"))
    });
}

#[when("the user right-clicks the Home tab")]
fn open_home_menu(world: &mut BddWorld) {
    let home = tabs::still_control(world, "tab", "Home");
    let place = tabs::center(&home);
    world.right_click_at(place).expect("right-click Home");
}

#[then("the context menu offers separate Close Tabs and Close All items")]
#[then("its context menu offers separate Close Tabs and Close All items")]
fn home_menu_has_close_commands(world: &mut BddWorld) {
    let _ = tabs::await_control(world, "list item", "Close Tabs");
    let _ = tabs::await_control(world, "list item", "Close All");
}

#[then("the open documents remain available in the tab strip")]
fn documents_stay_open(world: &mut BddWorld) {
    for position in 0..world.shell.open_documents.len() {
        let tab = tabs::opened(world, position);
        tabs::assert_open(world, &tab);
    }
}

#[given("the Home tab is visible but inactive")]
#[given("Home and the part window are adjacent in the tab strip")]
fn home_is_beside_the_part(world: &mut BddWorld) {
    let home = tabs::await_control(world, "tab", "Home");
    assert!(!home.checked, "expected Home behind the part");
    let part = tabs::opened_kind(world, "part");
    let part = tabs::tab_node(world, &part);
    assert!(tabs::center(&home)[0] < tabs::center(&part)[0]);
}

#[given("the part window is active with a sketch being edited")]
#[then("the part's sketch remains displayed and active")]
#[then("the part's sketch remains active")]
fn part_sketch_stays_active(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::assert_active(world, &part);
    sketches::assert_sketch_environment(world);
}

#[then("the part window remains open")]
fn part_window_stays_open(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::assert_open(world, &part);
}

#[then("the part window's sketch viewport and model browser are displayed")]
fn part_sketch_and_browser_are_shown(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    tabs::assert_active(world, &part);
    tabs::assert_browser_shows(world, &part);
}
