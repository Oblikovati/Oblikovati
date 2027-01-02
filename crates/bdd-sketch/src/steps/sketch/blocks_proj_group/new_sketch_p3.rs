// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use super::{new_sketch_tool, ops};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user create a fresh metric part document after each change")]
fn metric_parts_created(world: &mut BddWorld) {
    for plane in ["x-y", "y-z", "x-z"] {
        new_sketch_tool::set_startup(world, plane);
        new_sketch_tool::create_metric_part(world);
        new_sketch_tool::note_new_part(world, plane);
    }
}

#[then("x-y creates Part4 Sketch1 in FRONT view")]
fn first_route(world: &mut BddWorld) {
    new_sketch_tool::made_part(world, "x-y", "Part4", 2);
}

#[then("y-z creates Part5 Sketch1 in RIGHT view")]
fn second_route(world: &mut BddWorld) {
    new_sketch_tool::made_part(world, "y-z", "Part5", 0);
}

#[then("x-z creates Part6 Sketch1 in TOP orientation")]
fn third_route(world: &mut BddWorld) {
    new_sketch_tool::made_part(world, "x-z", "Part6", 1);
}

// The parts of the three routes were in edit without a press of Start 2D Sketch.
#[then("no separate Start 2D Sketch action is needed in those routes")]
fn last_route_is_in_edit(world: &mut BddWorld) {
    new_sketch_tool::is_new(world, "Sketch1");
}

#[then("No new sketch is restored accepted and verified")]
fn restore_startup_baseline(world: &mut BddWorld) {
    new_sketch_tool::set_startup(world, "No new sketch");
    new_sketch_tool::startup_is(world, "No new sketch");
    new_sketch_tool::create_metric_part(world);
    new_sketch_tool::has_only(world, &[]);
    new_sketch_tool::is_in_edit(world, false);
}

#[when("the user invoke Start 2D Sketch and choose XZ Plane")]
fn start_on_xz(world: &mut BddWorld) {
    new_sketch_tool::start_on(world, "XZ Plane");
}

#[then("Sketch2 is added in the Sketch editing environment")]
fn second_sketch_active(world: &mut BddWorld) {
    new_sketch_tool::is_new(world, "Sketch2");
}

#[then("the ViewCube reads TOP")]
fn cube_reads_top(world: &mut BddWorld) {
    new_sketch_tool::faces(world, "top");
}

#[then("the empty sketch status reads Fully Constrained")]
fn empty_fully_constrained(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}

#[when("the user invoke Start 2D Sketch and press Escape before choosing a plane")]
fn cancel_support_selection(world: &mut BddWorld) {
    new_sketch_tool::start_and_escape(world);
}

#[then("the reference-plane previews disappear")]
fn no_support_previews(world: &mut BddWorld) {
    new_sketch_tool::is_in_edit(world, false);
    expect::status(world, &["Ready"]);
}

#[then("the browser still contains only Sketch1")]
fn only_first_sketch(world: &mut BddWorld) {
    new_sketch_tool::has_only(world, &["Sketch1"]);
}

#[then("Sketch2 remains active in the Sketch editing environment")]
#[then("creation is not rolled back")]
fn still_editing_second_sketch(world: &mut BddWorld) {
    new_sketch_tool::is_new(world, "Sketch2");
}

#[when("the user press Ctrl+Z once")]
#[when("the user press Ctrl+Z again")]
fn undo_sketch_step(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("Sketch2 remains and its editing environment returns")]
fn undo_finish_reenters_sketch(world: &mut BddWorld) {
    new_sketch_tool::is_new(world, "Sketch2");
}

#[then("Sketch2 disappears from the model browser")]
fn undo_creation_removes_sketch(world: &mut BddWorld) {
    new_sketch_tool::has_only(world, &["Sketch1"]);
    new_sketch_tool::is_in_edit(world, false);
}

#[when("the user press Ctrl+Y twice in sequence")]
fn redo_creation_and_finish(world: &mut BddWorld) {
    ops::redo(world);
    new_sketch_tool::is_new(world, "Sketch2");
    ops::redo(world);
}

#[then("creation and Finish Sketch are restored in order")]
fn redo_restores_finished_sketch(world: &mut BddWorld) {
    new_sketch_tool::has_only(world, &["Sketch1", "Sketch2"]);
    new_sketch_tool::is_in_edit(world, false);
}
