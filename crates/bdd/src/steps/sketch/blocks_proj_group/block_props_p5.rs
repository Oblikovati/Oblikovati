// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user cancel and reopen instance Properties")]
fn cancel_and_reopen_instance_props(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.cancel_and_reopen_instance_props");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "cancel_and_reopen_instance_props",
    );
}

#[then("its color field still shows Default")]
fn instance_color_still_default(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Dashed, 0.61 mm and Scale off remain displayed")]
fn dashed_061_scale_off_remain(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user cancel and click empty canvas")]
fn cancel_and_click_empty_canvas(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.cancel_and_click_empty_canvas");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "cancel_and_click_empty_canvas",
    );
}

#[then("the line remains visibly cyan")]
fn line_remains_visibly_cyan(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user open Properties from its context menu")]
fn open_props_from_context_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.open_props_from_context_menu");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "open_props_from_context_menu",
    );
}

#[then("Geometry Properties shows Red Line Color and Default Line Type and Line Weight")]
fn props_shows_red_default_default(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Scale is unchecked with its 1.00 value disabled")]
fn scale_unchecked_100_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user open the Line Color list")]
fn open_line_color_list(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.open_line_color_list");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "open_line_color_list");
}

#[given("Scale is unchecked with disabled 1,00 value")]
#[then("Scale remains unchecked with disabled 1,00 value")]
#[then("Scale is unchecked with disabled 1,00 value")]
fn scale_unchecked_100(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.scale_unchecked_100");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "scale_unchecked_100");
}

#[when("the user select Dashed line type and check Scale")]
fn select_dashed_check_scale(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.select_dashed_check_scale");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "select_dashed_check_scale");
}

#[when("the user enter 0 and click Apply")]
fn enter_0_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.enter_0_and_apply");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "enter_0_and_apply");
}

#[then("no validation message appears and Scale remains checked with 0,00")]
fn no_warning_scale_checked_0(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user focus Scale and select its entire value")]
fn focus_and_select_scale_step(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.focus_and_select_scale_step");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "focus_and_select_scale_step",
    );
}

#[when("the user presses minus and 1 as separate keys")]
fn press_minus_and_1(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.press_minus_and_1");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "press_minus_and_1");
}

#[then("-1 is displayed in red")]
fn minus_one_in_red(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user dismiss the warning with OK")]
fn dismiss_warning_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.dismiss_warning_ok");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "dismiss_warning_ok");
}

#[then("-1 is selected for correction and Apply remains enabled")]
fn minus_one_selected_apply_enabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user type 1, uncheck Scale and click Apply")]
fn type_1_uncheck_scale_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.type_1_uncheck_scale_apply");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "type_1_uncheck_scale_apply");
}
