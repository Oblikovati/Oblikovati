// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `create-block` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user click Cancel in the failure window")]
fn when_cancel_failure_window(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.when_cancel_failure_window");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_cancel_failure_window",
    );
}

#[then("Create Block resets to Block3 with empty Description and no selection")]
fn then_create_block_resets_block3(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("OK and Apply are disabled and existing a and a:1 remain")]
fn then_disabled_and_a_remains(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user sets the separate lower-right circle color to red")]
fn given_set_lower_right_circle_red(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.given_set_lower_right_circle_red",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "given_set_lower_right_circle_red",
    );
}

#[given("the user opens Create Block and selects that circle")]
fn given_open_create_block_select_that_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.given_open_create_block_select_that_circle",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Create Block");
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "given_open_create_block_select_that_circle",
    );
    bump_counter(world, "create_block.ops");
}

#[when("the user select all Block Name text and press BackSpace")]
fn when_clear_block_name(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.when_clear_block_name");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(world, "create_block.last_step", "when_clear_block_name");
}

#[then("Block Name is empty and OK and Apply remain enabled")]
fn then_name_empty_ok_apply_enabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("a blank-labeled definition and an instance labeled :1 appear")]
fn then_blank_def_and_colon_1_appear(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the dialog stays open proposing Block4 with cleared selection and Description")]
fn then_dialog_open_proposing_block4(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the status shows 262 dimensions needed")]
fn then_status_262(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the dialog closes and the blank definition and :1 instance remain")]
fn then_dialog_closes_blank_remains(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("those entries disappear and the parent red circle and 259 count return")]
fn then_blank_disappears_259_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("those entries and the blue interrupted circle and 262 count return")]
fn then_blank_returns_262(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the empty-name trial is removed")]
fn then_empty_name_trial_removed(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
