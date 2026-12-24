// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (precise part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the base and displaced endpoint are clicked")]
fn place_copy(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("a second ellipse appears while the original remains")]
#[then("both outlines remain visible")]
fn both_ellipses(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("Done is clicked")]
fn done(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[given("Move Copy has created the displaced ellipse and Move is closed")]
fn copied_ellipse(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("only the original ellipse remains in the pair")]
#[then("the trial copy is removed again")]
fn original_only(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the displaced ellipse returns")]
fn copied_again(_world: &mut BddWorld) {
    expect::not_implemented("the displaced ellipse returns");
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
fn original_precise_position(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the ellipse returns to its displaced screen position")]
fn displaced_precise_position(_world: &mut BddWorld) {
    expect::not_implemented("the ellipse returns to its displaced screen position");
}
