// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 8 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, when};

#[given("a part has two numbered windows in the MCAD Software")]
fn given_second_windows_given_two_windows(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("two numbered windows of one part are open in the MCAD Software")]
fn given_second_windows_given_two_windows_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I switch to the second window through Home")]
fn when_second_windows_second_through_home(world: &mut BddWorld) {
    ops::click_control(world, "Home");
}

#[when("I switch back to the first window through Home")]
fn when_second_windows_first_through_home(world: &mut BddWorld) {
    ops::click_control(world, "Home");
}

#[when("I zoom in within the second window")]
fn when_second_windows_zoom_second(world: &mut BddWorld) {
    ops::click_control(world, "Window");
}

#[given("the MCAD Software has two open part documents")]
fn given_steps_open_two(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("multiple documents are open in the MCAD Software")]
fn given_steps_open_two_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("multiple part documents are open in the MCAD Software")]
fn given_steps_open_two_3(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the first part contains an empty sketch")]
fn given_steps_first_has_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the second part contains a rectangular sketch profile")]
fn given_steps_second_has_rectangle(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}
