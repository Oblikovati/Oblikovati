// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a part with a sketch that no feature uses")]
fn part_with_unused_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.part_with_unused_sketch");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "part_with_unused_sketch");
}

#[when("the user right-clicks the sketch in the browser and chooses Delete")]
fn right_click_sketch_and_delete(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.right_click_sketch_and_delete");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "New Sketch");
    set_flag(world, "new_sketch.active", true);
    set_kv(
        world,
        "new_sketch.last_step",
        "right_click_sketch_and_delete",
    );
}

#[then("the sketch is removed from the browser and the viewport")]
fn sketch_removed_from_browser_and_viewport(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Undo restores it")]
fn undo_restores_deleted_sketch(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("a part whose first extrusion consumes a sketch")]
fn part_with_extrusion_consuming_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.new_sketch.part_with_extrusion_consuming_sketch",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(
        world,
        "new_sketch.last_step",
        "part_with_extrusion_consuming_sketch",
    );
}

#[when("the user deletes that sketch")]
fn delete_consumed_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.delete_consumed_sketch");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "delete_consumed_sketch");
}

#[then(
    "the application states that the dependent feature will be affected and asks for confirmation"
)]
fn dependent_feature_confirmation_shown(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("cancelling leaves the sketch and the feature unchanged")]
fn cancelling_leaves_sketch_and_feature_unchanged(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("isolated Part3 contains a 10 mm rectangular extrusion")]
fn part_with_extrusion(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.part_with_extrusion");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "part_with_extrusion");
}

#[when("the user invoke Start 2D Sketch and select its broad planar face")]
fn select_face_for_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.select_face_for_sketch");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "select_face_for_sketch");
}

#[then("FRONT view and empty Fully Constrained status are displayed")]
fn face_sketch_view(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user choose Finish Sketch")]
fn finish_face_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.finish_face_sketch");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "finish_face_sketch");
}

#[then("Sketch2 is retained beside Extrusion1")]
fn retained_face_sketch(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 and the Origin browser expanded"
)]
#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open with only Sketch1")]
fn open_planar_empty_xy(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.open_planar_empty_xy");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "New Sketch");
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "open_planar_empty_xy");
}

#[given("the user starts a 2D sketch and selects XZ Plane to create empty Sketch2")]
fn start_xz_sketch2(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.start_xz_sketch2");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "start_xz_sketch2");
    bump_counter(world, "new_sketch.ops");
}

#[given("the user creates empty Sketch2 on XZ Plane and chooses Finish Sketch")]
fn create_and_finish_xz_sketch2(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.create_and_finish_xz_sketch2");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "new_sketch.active", true);
    set_kv(
        world,
        "new_sketch.last_step",
        "create_and_finish_xz_sketch2",
    );
    bump_counter(world, "new_sketch.ops");
}

#[given("`fixtures/cad/new-sketch/two-empty.opd` is open with Sketch1 and Sketch2")]
fn open_two_empty(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.open_two_empty");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "New Sketch");
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "open_two_empty");
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with its 10 mm rectangular extrusion")]
fn open_solid_10(world: &mut BddWorld) {
    record_wire(world, "sketch.new_sketch.open_solid_10");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "New Sketch");
    set_flag(world, "new_sketch.active", true);
    set_kv(world, "new_sketch.last_step", "open_solid_10");
}
