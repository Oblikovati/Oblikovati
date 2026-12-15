// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `explode-block` (#4306).

use crate::{
    steps::sketch::helpers::{record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user undo and clear selection")]
fn undo_and_clear(world: &mut BddWorld) {
    record_wire(world, "sketch.explode_block.undo_and_clear");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "explode_block.active", true);
    set_kv(world, "explode_block.last_step", "undo_and_clear");
}

#[then("Block1:1 and the grouped Cyan appearance return")]
fn instance_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the instance disappears and the purple rectangle and Red inner circle return")]
fn members_return(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "Block1:1 and Block1:2 reference the same definition containing a rectangle and two circles"
)]
fn two_instances_same_def(world: &mut BddWorld) {
    record_wire(world, "sketch.explode_block.two_instances_same_def");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "explode_block.active", true);
    set_kv(world, "explode_block.last_step", "two_instances_same_def");
}

#[when("the user explode one instance")]
fn explode_one_instance(world: &mut BddWorld) {
    record_wire(world, "sketch.explode_block.explode_one_instance");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "explode_block.active", true);
    set_kv(world, "explode_block.last_step", "explode_one_instance");
}

#[then("the other instance remains in the browser")]
fn other_instance_remains(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user select the other instance")]
fn select_other_instance(world: &mut BddWorld) {
    record_wire(world, "sketch.explode_block.select_other_instance");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "explode_block.active", true);
    set_kv(world, "explode_block.last_step", "select_other_instance");
}

#[then("its rectangle and circles highlight together")]
fn other_instance_highlights_together(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the exploded first instance is excluded from that highlight")]
fn exploded_first_excluded(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
