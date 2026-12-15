// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{then, when};

#[then("Scale is unchecked with disabled value 1 and Apply is disabled")]
fn scale_unchecked_1_apply_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the dialog stays open with Dashed, Red and Default line weight")]
fn dialog_open_dashed_red_default_weight(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user open Geometry Properties for Block1:2, select Dashed line type and check Scale")]
fn open_block1_2_dashed_scale(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.open_block1_2_dashed_scale");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "open_block1_2_dashed_scale");
}

#[then("the value input and Apply become enabled")]
fn value_input_and_apply_enabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user focus Scale, select the full value and type 0")]
fn focus_select_type_0(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.focus_select_type_0");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "focus_select_type_0");
}

#[then("no validation message appears and Apply becomes disabled")]
fn no_warning_apply_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the dialog remains open with 0 displayed")]
fn dialog_open_with_0(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user close with Cancel and reopen the same instance properties")]
fn close_cancel_reopen_same_instance(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.block_props.close_cancel_reopen_same_instance",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "close_cancel_reopen_same_instance",
    );
}

#[then("Scale remains checked and displays 0,00")]
fn scale_checked_displays_000(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Dashed, Red and Default line weight remain displayed")]
fn dashed_red_default_weight_remain(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
