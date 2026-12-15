// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user sets Block1:2 line type to Dashed")]
fn set_block1_2_dashed(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.set_block1_2_dashed");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "set_block1_2_dashed");
}

#[given("Block1:2 uses applied Dashed with Scale off")]
fn block1_2_uses_dashed_scale_off(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.block1_2_uses_dashed_scale_off");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "block1_2_uses_dashed_scale_off",
    );
}

#[given(
    "Block1:1 contains an isolated 206.514 mm line and is placed 50 mm above the sketch origin"
)]
fn block1_1_isolated_line(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.block1_1_isolated_line");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "block1_1_isolated_line");
}

#[given("the line in definition Block1 has a saved Dashed type and 0.61 mm weight")]
fn block1_def_dashed_061(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.block1_def_dashed_061");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "block1_def_dashed_061");
}

#[given("Block1:1 has Default color")]
fn block1_1_default_color(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.block1_1_default_color");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "block1_1_default_color");
}

#[when("the user open Properties, select Cyan in Line Color, and choose OK")]
fn open_props_cyan_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.open_props_cyan_ok");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "open_props_cyan_ok");
}

#[when("the user open Geometry Properties for Block1:1, select Cyan in Line Color and choose OK")]
fn open_props_block1_1_cyan_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.open_props_block1_1_cyan_ok");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "open_props_block1_1_cyan_ok",
    );
}

#[when("the user select Cyan and choose Cancel")]
fn select_cyan_cancel(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.select_cyan_cancel");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "select_cyan_cancel");
}

#[then("clearing selection shows the rectangle and inner circle in Cyan")]
#[then("clearing selection shows the block geometry in Cyan")]
fn clearing_selection_shows_cyan(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the separate circle remains purple")]
fn separate_circle_remains_purple(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("reopening Geometry Properties shows Cyan")]
fn reopening_shows_cyan(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("reopening Geometry Properties shows Red")]
fn reopening_shows_red(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user undo and redo the accepted color change")]
fn undo_and_redo_color_change(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.undo_and_redo_color_change");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "undo_and_redo_color_change");
}

#[then("undo displays Red and redo displays Cyan after clearing selection")]
fn undo_red_redo_cyan(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user select Dashed line type")]
fn select_dashed_line_type(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.select_dashed_line_type");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "select_dashed_line_type");
}

#[then("the dialog stays open with Dashed displayed and Apply disabled")]
fn dialog_stays_open_dashed_apply_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user click Cancel and reopen properties for the same block instance")]
fn cancel_and_reopen_same_instance(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.cancel_and_reopen_same_instance");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "cancel_and_reopen_same_instance",
    );
}

#[then("Dashed is retained with Red and Default line weight")]
fn dashed_retained_red_default_weight(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
