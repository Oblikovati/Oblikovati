// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 3 of 10) (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part is open in the main workspace")]
fn given_detached_part_context(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the part context is active in the main workspace")]
fn given_detached_part_context_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I click the detached drawing sheet")]
fn when_detached_click_detached_sheet(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[when("the user clicks the detached drawing sheet")]
fn when_detached_click_detached_sheet_2(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[then("the main application browser displays the drawing tree")]
fn then_detached_main_drawing_tree(_world: &mut BddWorld) {
    expect::not_implemented("the main application browser displays the drawing tree");
}

#[then("the main application ribbon displays drawing-context tabs")]
fn then_detached_main_drawing_tabs(_world: &mut BddWorld) {
    expect::not_implemented("the main application ribbon displays drawing-context tabs");
}

#[then("the main application browser displays the part tree")]
fn then_detached_main_part_tree(_world: &mut BddWorld) {
    expect::not_implemented("the main application browser displays the part tree");
}

#[then("the main application ribbon displays part-context tabs")]
fn then_detached_main_part_tabs(_world: &mut BddWorld) {
    expect::not_implemented("the main application ribbon displays part-context tabs");
}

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
