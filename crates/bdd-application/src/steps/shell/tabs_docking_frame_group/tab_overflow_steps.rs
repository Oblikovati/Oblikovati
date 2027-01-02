// SPDX-License-Identifier: GPL-2.0-only
//! Steps for a tab strip that has more tabs than room (#4308).

use super::{ops, tab_driver as tabs};
use crate::{steps::shell::live_shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};

const FOLDER: &str = "fixtures/cad/document-tabs-native/overflow";
const EARLIER: &str = "Earlier tabs";

#[given(
    "the user opens `Window01.opd` through `Window12.opd` from `fixtures/cad/document-tabs-native/overflow` in order"
)]
fn open_twelve_parts(world: &mut BddWorld) {
    for number in 1..=12 {
        ops::open_fixture(world, &format!("{FOLDER}/Window{number:02}.opd"));
    }
}

#[given("the tab strip overflows its available width")]
fn strip_overflows(world: &mut BddWorld) {
    let _ = tabs::await_control(world, "button", EARLIER);
}

fn assert_first_tab_hidden(world: &BddWorld) {
    let first = tabs::opened(world, 0);
    tabs::await_absent(world, "tab", &first.name);
}

#[given(
    "the tab for `fixtures/cad/document-tabs-native/overflow/Window01.opd` is outside the visible portion of the strip"
)]
fn first_tab_is_hidden(world: &mut BddWorld) {
    assert_first_tab_hidden(world);
}

#[when("the user selects that part from the View tab's Switch menu")]
#[when("I select that part from the View tab's Switch menu")]
fn choose_first_from_switch(world: &mut BddWorld) {
    let first = tabs::opened(world, 0);
    tabs::click(world, "tab", "View");
    tabs::click(world, "button", "Switch");
    tabs::click(world, "list item", &first.name);
}

#[then("the tab strip shifts to show its active tab")]
fn strip_shows_active_tab(world: &mut BddWorld) {
    let first = tabs::opened(world, 0);
    tabs::assert_active(world, &first);
}

#[then("the part's viewport and model browser are displayed")]
fn first_part_is_shown(world: &mut BddWorld) {
    let first = tabs::opened(world, 0);
    tabs::assert_browser_shows(world, &first);
    capture_and_verify_vulkan_frame(world, "revealed-part");
}
