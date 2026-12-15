// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (helpers) (#4306).

use crate::{
    steps::sketch::helpers::{record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, when};

#[given("a copy of `fixtures/cad/sketch-copy/circle-source.opd` is open with Sketch1 being edited")]
fn open_circle_source(world: &mut BddWorld) {
    set_flag(world, "tf.copy_helpers.open_circle_source", true);
}

#[given(
    "a copy of `fixtures/cad/sketch-copy/ellipse-source.opd` is open with Sketch1 being edited"
)]
fn open_ellipse_source(world: &mut BddWorld) {
    set_flag(world, "tf.copy_helpers.open_ellipse_source", true);
}

#[given(
    "a copy of `fixtures/cad/sketch-copy/hourglass-source.opd` is open with Sketch1 being edited"
)]
fn open_hourglass_source(world: &mut BddWorld) {
    set_flag(world, "tf.copy_helpers.open_hourglass_source", true);
}

#[given(
    "a copy of `fixtures/cad/sketch-move/ellipse-offset.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_ellipse_offset_right(world: &mut BddWorld) {
    set_flag(world, "tf.copy_helpers.open_ellipse_offset_right", true);
}

#[when("Undo is pressed again")]
fn press_undo_again(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_helpers.press_undo_again");
    set_flag(world, "tf.copy_helpers.press_undo_again", true);
}

#[when("Undo is pressed twice")]
fn press_undo_twice(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_helpers.press_undo_twice");
    set_flag(world, "tf.copy_helpers.press_undo_twice", true);
}

#[when("Redo is pressed")]
fn press_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_helpers.press_redo");
    set_flag(world, "tf.copy_helpers.press_redo", true);
}

#[when("Escape is pressed before accepting the base")]
#[when("Escape is pressed before a base point is accepted")]
fn press_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_helpers.press_escape");
    set_flag(world, "tf.copy_helpers.press_escape", true);
}
