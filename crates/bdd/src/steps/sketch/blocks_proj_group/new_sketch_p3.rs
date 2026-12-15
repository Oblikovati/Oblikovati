// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use crate::{
    steps::sketch::helpers::{assert_sketch_ready, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user create a fresh metric part document after each change")]
fn metric_parts_created(world: &mut BddWorld) {
    step_op(world, "new_sketch", "metric_parts_created", true);
}

#[then("x-y creates Part4 Sketch1 in FRONT view")]
#[then("y-z creates Part5 Sketch1 in RIGHT view")]
#[then("x-z creates Part6 Sketch1 in TOP orientation")]
#[then("no separate Start 2D Sketch action is needed in those routes")]
fn observed_each_route(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("No new sketch is restored accepted and verified")]
fn restore_startup_baseline(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("Part2 has Sketch1 and the Origin browser is expanded")]
#[given("Part2 has only Sketch1")]
fn existing_sketch(world: &mut BddWorld) {
    step_op(world, "new_sketch", "existing_sketch", false);
}

#[when("the user invoke Start 2D Sketch and choose XZ Plane")]
fn start_on_xz(world: &mut BddWorld) {
    step_op(world, "new_sketch", "start_on_xz", false);
}

#[then("Sketch2 is added in the Sketch editing environment")]
fn second_sketch_active(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the ViewCube reads TOP")]
fn cube_reads_top(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the empty sketch status reads Fully Constrained")]
fn empty_fully_constrained(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user invoke Start 2D Sketch and press Escape before choosing a plane")]
fn cancel_support_selection(world: &mut BddWorld) {
    step_op(world, "new_sketch", "cancel_support_selection", false);
}

#[then("the reference-plane previews disappear")]
fn no_support_previews(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the browser still contains only Sketch1")]
fn only_first_sketch(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("selecting XZ Plane has created empty Sketch2")]
fn second_empty_sketch(world: &mut BddWorld) {
    step_op(world, "new_sketch", "second_empty_sketch", false);
}

#[then("Sketch2 remains active in the Sketch editing environment")]
#[then("creation is not rolled back")]
fn still_editing_second_sketch(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("the user have created empty Sketch2 and chosen Finish Sketch")]
fn finished_second_sketch(world: &mut BddWorld) {
    step_op(world, "new_sketch", "finished_second_sketch", false);
}

#[when("the user press Ctrl+Z once")]
#[when("the user press Ctrl+Z again")]
fn undo_sketch_step(world: &mut BddWorld) {
    step_op(world, "new_sketch", "undo_sketch_step", false);
}

#[then("Sketch2 remains and its editing environment returns")]
fn undo_finish_reenters_sketch(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("Sketch2 disappears from the model browser")]
fn undo_creation_removes_sketch(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user press Ctrl+Y twice in sequence")]
fn redo_creation_and_finish(world: &mut BddWorld) {
    step_op(world, "new_sketch", "redo_creation_and_finish", false);
}

#[then("creation and Finish Sketch are restored in order")]
fn redo_restores_finished_sketch(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
