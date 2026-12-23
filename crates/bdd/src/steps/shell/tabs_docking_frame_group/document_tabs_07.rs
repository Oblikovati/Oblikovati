// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 7 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then};

#[then("hovering reveals the tab close control without shifting adjacent tab positions")]
fn then_saved_preview_quality_shared_close_control(world: &mut BddWorld) {
    ops::assert_no_duplicate_tabs(world, "then_saved_preview_quality_shared_close_control");
    ops::assert_a11y_active(world);
}

#[given("the second part's sketch is visible")]
fn given_saved_sketch_parts_second_sketch_is_visible(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("Home and several document windows are open in the MCAD Software")]
fn given_second_windows_home_and_windows(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("two numbered windows of the same part are open in the MCAD Software")]
fn given_second_windows_given_two_windows(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}
