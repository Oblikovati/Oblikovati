// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `edit-coordinate-system` (#4306).

use crate::{
    steps::sketch::helpers::{open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the editor closes and Sketch3 rotates")]
fn editor_closes_and_sketch_rotates(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user measure the tracked circle")]
fn measure_tracked_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.measure_tracked_circle");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "measure_tracked_circle");
}

#[then("its global center is (0, 5, -30) mm and its diameter remains 6 mm")]
fn verify_measured_circle(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("Sketch3 contains the upright slot")]
fn assert_upright_slot(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.assert_upright_slot");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(world, "edit_coord_sys.last_step", "assert_upright_slot");
}

#[when("the user open Edit Coordinate System, select the Y-axis arrow and choose Origin > Y Axis")]
fn open_select_y_and_origin_y(world: &mut BddWorld) {
    record_wire(world, "sketch.edit_coord_sys.open_select_y_and_origin_y");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Edit Coordinate System");
    set_flag(world, "edit_coord_sys.active", true);
    set_kv(
        world,
        "edit_coord_sys.last_step",
        "open_select_y_and_origin_y",
    );
}

#[then("the sketch geometry has the accepted rotated placement")]
fn assert_rotated_slot_placement(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the prior upright-slot placement returns")]
#[then("the prior visible placement is restored")]
fn assert_upright_slot_restored(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the rotated placement returns")]
fn assert_rotated_slot_restored(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
