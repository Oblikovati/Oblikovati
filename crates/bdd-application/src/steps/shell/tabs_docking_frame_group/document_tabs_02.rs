// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 2 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::given;

#[given("a new part with an unsaved sketch is active in the MCAD Software")]
fn given_closing_new_part_with_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the part is in the modeling environment")]
fn given_closing_in_modeling(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("another part was active before the new part was created")]
fn given_closing_previous_part(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}
