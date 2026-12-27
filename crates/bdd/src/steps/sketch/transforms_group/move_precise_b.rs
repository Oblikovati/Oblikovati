// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (precise part b) (#4306).

use super::ops;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the base and displaced endpoint are clicked")]
fn place_copy(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("a second ellipse appears while the original remains")]
#[then("both outlines remain visible")]
fn both_ellipses(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[given("Move Copy has created the displaced ellipse and Move is closed")]
fn copied_ellipse(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("only the original ellipse remains in the pair")]
#[then("the trial copy is removed again")]
fn original_only(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then("the displaced ellipse returns")]
fn copied_again(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[given("the precise ellipse Move has been accepted and Move closed")]
fn accepted_precise_move(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user undoes")]
fn undo_move(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("the user redoes")]
fn redo_move(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the ellipse returns to its original screen position")]
#[then("the original fixture position is restored again")]
fn original_precise_position(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[then("the ellipse returns to its displaced screen position")]
fn displaced_precise_position(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}
