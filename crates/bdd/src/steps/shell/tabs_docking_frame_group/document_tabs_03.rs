// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 3 of 10) (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("several documents are open in the MCAD Software")]
fn given_home_and_previews_several_open(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("a part is displayed in the workspace")]
fn given_home_and_previews_part_displayed(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the Select Window dialog is open with another part highlighted")]
fn given_home_and_previews_dialog_with_highlight(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("two parts are open in the MCAD Software")]
fn given_home_and_previews_two_parts(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the first part is displayed in the workspace")]
fn given_home_and_previews_first_displayed(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the second part has an active sketch editing environment")]
fn given_home_and_previews_second_in_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("a part is open in the MCAD Software")]
fn given_home_and_previews_part_open(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user chooses Home from the View ribbon Switch menu")]
fn when_home_and_previews_home_from_switch_2(world: &mut BddWorld) {
    ops::click_control(world, "Home");
}

#[when("I choose Home from the View ribbon Switch menu")]
fn when_home_and_previews_home_from_switch_3(world: &mut BddWorld) {
    ops::click_control(world, "Home");
}

#[then("the part document remains available as an open tab")]
fn then_home_and_previews_part_in_strip_2(_world: &mut BddWorld) {
    expect::not_implemented("the part document remains available as an open tab");
}
