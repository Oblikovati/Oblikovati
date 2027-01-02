// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 1 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then};

#[then("no save prompt is displayed")]
fn then_closing_no_prompt(world: &mut BddWorld) {
    ops::assert_no_modal_prompt(world, "then_closing_no_prompt");
}

#[given("other documents are also open")]
fn given_closing_others_open(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("a new part is open in the MCAD Software")]
fn given_closing_new_part_open(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("I am editing a sketch in the part")]
fn given_closing_editing_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the user is editing a sketch in the part")]
fn given_closing_editing_sketch_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("I am editing that sketch")]
fn given_closing_editing_sketch_3(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the user is editing that sketch")]
fn given_closing_editing_sketch_4(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("a new part contains an unsaved sketch in the MCAD Software")]
fn given_closing_part_with_open_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}
