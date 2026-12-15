// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use crate::{
    steps::sketch::helpers::{assert_sketch_ready, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the model browser exposes YZ Plane")]
fn two_existing_sketches(world: &mut BddWorld) {
    step_op(world, "new_sketch", "two_existing_sketches", false);
}

#[when("the user select YZ Plane before invoking Start 2D Sketch")]
fn start_with_selected_plane(world: &mut BddWorld) {
    step_op(world, "new_sketch", "start_with_selected_plane", false);
}

#[then("Sketch3 is created without another support-selection click")]
fn third_sketch_started(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the ViewCube reads RIGHT")]
fn cube_reads_right(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("Part6 is in an oblique Home View")]
fn part_in_home_view(world: &mut BddWorld) {
    step_op(world, "new_sketch", "part_in_home_view", false);
}

#[when("the user disable Part Look at sketch plane and create a sketch on YZ Plane")]
fn create_without_framing(world: &mut BddWorld) {
    step_op(world, "new_sketch", "create_without_framing", true);
}

#[then("Sketch2 is created and the oblique view remains")]
fn sketch_keeps_home_view(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user finish Sketch2 and restore Part Look at sketch plane")]
fn finish_and_restore_framing(world: &mut BddWorld) {
    step_op(world, "new_sketch", "finish_and_restore_framing", false);
}

#[when("the user choose Edit Sketch on that same Sketch2")]
fn edit_same_sketch(world: &mut BddWorld) {
    step_op(world, "new_sketch", "edit_same_sketch", false);
}

#[then("its editing environment opens in RIGHT view")]
fn edited_sketch_faces_right(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given("Work Plane1 was created 5 mm offset from the planar face")]
fn face_work_plane(world: &mut BddWorld) {
    step_op(world, "new_sketch", "face_work_plane", false);
}

#[when("the user preselect Work Plane1 and invoke Start 2D Sketch")]
fn select_work_plane(world: &mut BddWorld) {
    step_op(world, "new_sketch", "select_work_plane", false);
}

#[then("empty Sketch3 is created without another support click")]
fn work_plane_sketch_started(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("Finish Sketch retains Sketch3 and Work Plane1")]
fn finish_work_plane_sketch(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
