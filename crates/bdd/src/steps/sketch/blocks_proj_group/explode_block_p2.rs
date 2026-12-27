// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `explode-block` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user undo and clear selection")]
fn undo_and_clear(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("Block1:1 and the grouped Cyan appearance return")]
fn instance_returns(_world: &mut BddWorld) {
    expect::not_implemented("Block1:1 and the grouped Cyan appearance return");
}

#[then("the instance disappears and the purple rectangle and Red inner circle return")]
fn members_return(_world: &mut BddWorld) {
    expect::not_implemented(
        "the instance disappears and the purple rectangle and Red inner circle return",
    );
}

#[given(
    "Block1:1 and Block1:2 reference the same definition containing a rectangle and two circles"
)]
fn two_instances_same_def(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user explode one instance")]
fn explode_one_instance(world: &mut BddWorld) {
    ops::explode_block(world);
}

#[then("the other instance remains in the browser")]
fn other_instance_remains(_world: &mut BddWorld) {
    expect::not_implemented("the other instance remains in the browser");
}

#[when("the user select the other instance")]
fn select_other_instance(world: &mut BddWorld) {
    ops::explode_block(world);
}

#[then("its rectangle and circles highlight together")]
fn other_instance_highlights_together(_world: &mut BddWorld) {
    expect::not_implemented("its rectangle and circles highlight together");
}

#[then("the exploded first instance is excluded from that highlight")]
fn exploded_first_excluded(_world: &mut BddWorld) {
    expect::not_implemented("the exploded first instance is excluded from that highlight");
}
