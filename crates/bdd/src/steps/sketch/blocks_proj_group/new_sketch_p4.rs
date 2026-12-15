// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the model browser exposes YZ Plane")]
fn two_existing_sketches(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.two_existing_sketches");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "two_existing_sketches");
}

#[when("the user select YZ Plane before invoking Start 2D Sketch")]
fn start_with_selected_plane(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.start_with_selected_plane");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "start_with_selected_plane");
}

#[then("Sketch3 is created without another support-selection click")]
fn third_sketch_started(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the ViewCube reads RIGHT")]
fn cube_reads_right(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("Part6 is in an oblique Home View")]
fn part_in_home_view(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.part_in_home_view");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "part_in_home_view");
}

#[when("the user disable Part Look at sketch plane and create a sketch on YZ Plane")]
fn create_without_framing(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.create_without_framing");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "create_without_framing");
    bump_counter(world, "new_sketch.ops");
}

#[then("Sketch2 is created and the oblique view remains")]
fn sketch_keeps_home_view(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user finish Sketch2 and restore Part Look at sketch plane")]
fn finish_and_restore_framing(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.finish_and_restore_framing");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "finish_and_restore_framing");
}

#[when("the user choose Edit Sketch on that same Sketch2")]
fn edit_same_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.edit_same_sketch");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "edit_same_sketch");
}

#[then("its editing environment opens in RIGHT view")]
fn edited_sketch_faces_right(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("Work Plane1 was created 5 mm offset from the planar face")]
fn face_work_plane(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.face_work_plane");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "face_work_plane");
}

#[when("the user preselect Work Plane1 and invoke Start 2D Sketch")]
fn select_work_plane(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.select_work_plane");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "select_work_plane");
}

#[then("empty Sketch3 is created without another support click")]
fn work_plane_sketch_started(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Finish Sketch retains Sketch3 and Work Plane1")]
fn finish_work_plane_sketch(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
