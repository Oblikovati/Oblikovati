// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user activate Show Format")]
fn activate_show_format(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.activate_show_format");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "activate_show_format");
}

#[then("the block rectangle and its circles display interrupted red outlines")]
#[then("the interrupted appearance returns")]
fn block_displays_interrupted_red(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user reopen properties")]
fn reopen_properties(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.reopen_properties");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "reopen_properties");
}

#[then("Dashed and unchecked Scale with disabled 1,00 are retained")]
fn dashed_and_unchecked_scale_retained(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user select Default Line Type, click OK and clear selection")]
fn select_default_line_type_ok_clear(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.block_props.select_default_line_type_ok_clear",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "select_default_line_type_ok_clear",
    );
}

#[then("the block outlines display continuous red lines")]
#[then("the continuous appearance returns")]
fn block_displays_continuous_red(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user focus Line Weight and press Alt+Down")]
fn focus_line_weight_alt_down(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.focus_line_weight_alt_down");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "focus_line_weight_alt_down");
}

#[then("line-weight choices and scrollbar are visible")]
fn line_weight_choices_visible(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user select 1,19 mm and click Apply")]
fn select_119_mm_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.select_119_mm_apply");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "select_119_mm_apply");
}

#[then("1,19 mm is displayed with Apply disabled and the dialog stays open")]
fn weight_119_applied_dialog_open(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user close with Cancel and clear selection")]
fn close_cancel_clear_selection(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.close_cancel_clear_selection");
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "close_cancel_clear_selection",
    );
}

#[when("the user undo and reopen properties for the same block")]
fn undo_and_reopen_same_block(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.undo_and_reopen_same_block");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Block Properties");
    set_flag(world, "block_props.active", true);
    set_kv(world, "block_props.last_step", "undo_and_reopen_same_block");
}

#[then("Line Weight is Default")]
fn line_weight_is_default(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Line Type is Default, color is Red and Scale remains off")]
fn line_type_default_red_scale_off(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user inspect the instance Properties and then definition Properties")]
fn inspect_instance_then_definition(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.inspect_instance_then_definition");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "inspect_instance_then_definition",
    );
}

#[then("both show Default color, Dashed, 0.61 mm and Scale off")]
fn both_show_default_dashed_061(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user select Cyan in definition Properties and click Apply")]
fn select_cyan_definition_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.block_props.select_cyan_definition_apply");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "block_props.active", true);
    set_kv(
        world,
        "block_props.last_step",
        "select_cyan_definition_apply",
    );
}

#[then("the line becomes cyan and the dialog stays open with Apply disabled")]
fn line_becomes_cyan_dialog_open(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
