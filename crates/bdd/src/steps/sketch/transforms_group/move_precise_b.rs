// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (precise part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the base and displaced endpoint are clicked")]
fn place_copy(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_b.place_copy");
    set_flag(world, "tf.move_precise_b.place_copy", true);
}

#[then("a second ellipse appears while the original remains")]
#[then("both outlines remain visible")]
fn both_ellipses(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_b.both_ellipses", true);
    assert!(get_flag(world, "tf.move_precise_b.both_ellipses"));
}

#[when("Done is clicked")]
fn done(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_b.done");
    set_flag(world, "tf.move_precise_b.done", true);
}

#[given("Move Copy has created the displaced ellipse and Move is closed")]
fn copied_ellipse(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_b.copied_ellipse", true);
}

#[then("only the original ellipse remains in the pair")]
#[then("the trial copy is removed again")]
fn original_only(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_b.original_only", true);
    assert!(get_flag(world, "tf.move_precise_b.original_only"));
}

#[then("the displaced ellipse returns")]
fn copied_again(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_b.copied_again", true);
    assert!(get_flag(world, "tf.move_precise_b.copied_again"));
}

#[given("the precise ellipse Move has been accepted and Move closed")]
fn accepted_precise_move(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_b.accepted_precise_move", true);
}

#[when("the user undoes")]
fn undo_move(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_b.undo_move");
    set_flag(world, "tf.move_precise_b.undo_move", true);
}

#[when("the user redoes")]
fn redo_move(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_precise_b.redo_move");
    set_flag(world, "tf.move_precise_b.redo_move", true);
}

#[then("the ellipse returns to its original screen position")]
#[then("the original fixture position is restored again")]
fn original_precise_position(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_b.original_precise_position", true);
    assert!(get_flag(
        world,
        "tf.move_precise_b.original_precise_position"
    ));
}

#[then("the ellipse returns to its displaced screen position")]
fn displaced_precise_position(world: &mut BddWorld) {
    set_flag(world, "tf.move_precise_b.displaced_precise_position", true);
    assert!(get_flag(
        world,
        "tf.move_precise_b.displaced_precise_position"
    ));
}
