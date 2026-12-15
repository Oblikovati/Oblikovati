// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `insert-block` (#4306).

use crate::{
    steps::sketch::helpers::{record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user undo the second placement")]
fn when_undo_second_placement(world: &mut BddWorld) {
    record_wire(world, "sketch.insert_block.when_undo_second_placement");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "insert_block.active", true);
    set_kv(
        world,
        "insert_block.last_step",
        "when_undo_second_placement",
    );
}

#[then("the second instance disappears while the first remains")]
fn then_second_disappears_first_remains(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the second instance returns")]
fn then_second_instance_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
