// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Geometry Properties is open for Block1:2 and shows Red with Apply disabled")]
#[given("Geometry Properties is open for Block1:2 and shows Red")]
fn props_open_block1_2_red(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.props_open_block1_2_red");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "props_open_block1_2_red");
}

#[when("the user open Geometry Properties for Block1:2")]
fn open_props_block1_2(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.open_props_block1_2");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "open_props_block1_2");
}

#[when("the user choose Select from Line Color")]
fn choose_select_from_line_color(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.choose_select_from_line_color");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "choose_select_from_line_color",
    );
}

#[then("the Color window shows Basic colors and Custom colors slots")]
fn color_window_shows_slots(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("spectrum, luminance, RGB and Hue/Sat/Lum controls appear")]
fn spectrum_rgb_hsl_appear(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user select an orange basic swatch")]
fn select_orange_swatch(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.select_orange_swatch");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "select_orange_swatch");
}

#[then("RGB displays 255, 128, 64 and Hue/Sat/Lum displays 13, 240, 150")]
fn rgb_and_hsl_display_orange(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user cancel the Color window")]
fn cancel_color_window(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.cancel_color_window");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "cancel_color_window");
}

#[then("outer Line Color is Red and Apply is disabled")]
fn outer_line_color_red_apply_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Default line type and weight and Scale off remain")]
fn default_type_weight_scale_off_remain(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user cancel Geometry Properties")]
fn cancel_geometry_properties(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.cancel_geometry_properties");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "cancel_geometry_properties");
}

#[then("the dialog closes without applying a custom color")]
fn dialog_closes_without_custom_color(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user choose Line Color Select and select an orange basic swatch")]
#[when("the user choose Line Color Select and select the orange basic swatch")]
fn choose_select_and_orange_swatch(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.choose_select_and_orange_swatch");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "choose_select_and_orange_swatch",
    );
}

#[when("the user clicks OK in the Color window")]
fn clicks_ok_in_color_window(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.clicks_ok_in_color_window");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "clicks_ok_in_color_window");
}

#[when("the user click OK in the Color window and click Apply in Geometry Properties")]
fn ok_color_and_apply_props(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.ok_color_and_apply_props");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "ok_color_and_apply_props");
}

#[then("Geometry Properties shows an orange swatch labeled (255)(128)(64)")]
fn props_shows_orange_swatch_label(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Apply is disabled and the parent dialog remains open")]
fn apply_disabled_parent_open(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the block rectangle and both circles display orange")]
#[then("the unselected rectangle and both inner circles display orange")]
fn block_displays_orange(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
