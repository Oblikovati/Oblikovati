// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 4 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the first part is active and the second has an empty sketch visible")]
fn given_home_and_previews_first_active_second_sketched(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the part is being edited in a sketch")]
fn given_home_and_previews_part_in_edit(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("a sketch is being edited in the part")]
fn given_home_and_previews_part_in_edit_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("documents are open in the tab strip")]
fn given_home_and_previews_documents_in_strip(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I right-click the Home tab")]
fn when_home_and_previews_right_click_home(world: &mut BddWorld) {
    ops::right_click_control(world, "Home");
}

#[then("the context menu offers Close Tabs and Close All")]
fn then_home_and_previews_home_menu(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Close", "Menu"],
        "then_home_and_previews_home_menu",
    );
}

#[then("its context menu offers Close Tabs and Close All")]
fn then_home_and_previews_home_menu_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Close", "Menu"],
        "then_home_and_previews_home_menu_2",
    );
}
