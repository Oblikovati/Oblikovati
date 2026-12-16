// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (helpers) (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, when};

#[given("a copy of `fixtures/cad/sketch-copy/circle-source.opd` is open with Sketch1 being edited")]
fn open_circle_source(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-copy/circle-source.opd");
}

#[given(
    "a copy of `fixtures/cad/sketch-copy/ellipse-source.opd` is open with Sketch1 being edited"
)]
fn open_ellipse_source(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-copy/ellipse-source.opd");
}

#[given(
    "a copy of `fixtures/cad/sketch-copy/hourglass-source.opd` is open with Sketch1 being edited"
)]
fn open_hourglass_source(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-copy/hourglass-source.opd");
}

#[given(
    "a copy of `fixtures/cad/sketch-move/ellipse-offset.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_ellipse_offset_right(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-move/ellipse-offset.opd");
}

#[when("Undo is pressed again")]
fn press_undo_again(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("Undo is pressed twice")]
fn press_undo_twice(world: &mut BddWorld) {
    ops::undo(world);
    ops::undo(world);
}

#[when("Redo is pressed")]
fn press_redo(world: &mut BddWorld) {
    ops::redo(world);
}

#[when("Escape is pressed before accepting the base")]
#[when("Escape is pressed before a base point is accepted")]
fn press_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}
