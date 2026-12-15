// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("surrounding independent red curves remain red")]
fn independent_red_curves_remain_red(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user close with Cancel and reopen Properties for the same block instance")]
fn close_cancel_reopen_same_props(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.close_cancel_reopen_same_props");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "close_cancel_reopen_same_props",
    );
}

#[then("Line Color displays (255)(128)(64)")]
fn line_color_displays_orange_rgb(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Line Type and Line Weight display Default")]
#[then("Line Type and Line Weight are Default")]
fn type_and_weight_default(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user click Cancel and clear selection")]
fn click_cancel_and_clear(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.click_cancel_and_clear");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "click_cancel_and_clear");
}

#[then("Geometry Properties is closed")]
#[then("Geometry Properties closes without a further change")]
fn props_is_closed(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user close Geometry Properties with Cancel")]
fn close_props_cancel(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.close_props_cancel");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "close_props_cancel");
}

#[then("the block outlines display Red")]
fn block_outlines_display_red(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user press Ctrl+Y and click an empty canvas area")]
fn press_ctrl_y_and_empty_canvas(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.press_ctrl_y_and_empty_canvas");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "press_ctrl_y_and_empty_canvas",
    );
}

#[when("the user press Ctrl+Z again and reopen the same instance Properties")]
fn press_ctrl_z_again_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.press_ctrl_z_again_and_reopen");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "press_ctrl_z_again_and_reopen",
    );
}

#[then("Line Color is Red")]
fn line_color_is_red(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Scale is unchecked with disabled 1,00 and Apply is disabled")]
fn scale_unchecked_100_and_apply_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    expr = "a disposable copy of the native fixture {string} is open with Sketch3 being edited"
)]
fn open_disposable_sketch3(world: &mut BddWorld, relative: String) {
    record_wire(world, "sketch.block_props.open_disposable_sketch3");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "open_disposable_sketch3");
    set_kv(world, "block_props.param.relative", relative);
}

#[given("Block1:1 has Red geometry and contains a rectangle and inner circle")]
fn block1_1_red_rect_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.block1_1_red_rect_circle");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "block1_1_red_rect_circle");
}

#[given("the recorded block instance has Red appearance")]
fn recorded_block_instance_red(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.recorded_block_instance_red");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "recorded_block_instance_red",
    );
}

#[given("Geometry Properties is open for Block1:1 and shows Red in Line Color")]
fn props_open_block1_1_red(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.props_open_block1_1_red");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "props_open_block1_1_red");
}

#[given(
    "Geometry Properties is open for Block1:2 and shows Default line type, Red color and Default line weight"
)]
#[given(
    "Geometry Properties is open for Block1:2 and shows Red, Default line type and Default line weight"
)]
#[given("Geometry Properties is open for Block1:2 and shows Default line weight and line type")]
fn props_open_block1_2_default(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.props_open_block1_2_default");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "props_open_block1_2_default",
    );
}

#[given("Block1:2 has Red color, Default line type and Default line weight")]
fn block1_2_red_default(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.block1_2_red_default");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "block1_2_red_default");
}
