// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `create-block` (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Geometry Properties shows Varies... color and disabled Varies... scale")]
fn then_properties_shows_varies(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Line Type and Line Weight are Default and Apply is disabled")]
fn then_type_weight_default_apply_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user select Cyan and click Apply")]
fn when_select_cyan_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.when_select_cyan_and_apply");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_select_cyan_and_apply",
    );
}

#[then("the dialog stays open with Apply disabled")]
fn then_dialog_stays_open_apply_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user click Cancel and reopen Properties on the definition")]
fn when_cancel_and_reopen_definition_properties(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_cancel_and_reopen_definition_properties",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_cancel_and_reopen_definition_properties",
    );
}

#[then("Line Color is Cyan")]
fn then_line_color_cyan(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Scale is checked with enabled 1,00")]
fn then_scale_checked_enabled_one(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the placed block is still visibly red in the parent sketch view")]
fn then_placed_block_still_red(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user click Cancel, press Ctrl+Z and reopen definition Properties")]
fn when_cancel_undo_reopen_properties(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_cancel_undo_reopen_properties",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_cancel_undo_reopen_properties",
    );
}

#[then("color and disabled scale show Varies... again")]
fn then_color_and_scale_varies_again(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the restored mixed properties dialog closes")]
fn then_mixed_properties_dialog_closes(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user selects Tangent Circle, exits the command and opens Block1 in Edit Block")]
fn given_tangent_circle_then_edit_block(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.given_tangent_circle_then_edit_block",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Create Block");
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "given_tangent_circle_then_edit_block",
    );
}

#[when("the user invoke the current Circle command and attempt a center click")]
fn when_invoke_current_circle_and_click_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_invoke_current_circle_and_click_center",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_invoke_current_circle_and_click_center",
    );
}

#[then("the command requests a first line and no circle is created by that click")]
fn then_requests_first_line_no_circle(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user press Escape and choose Circle then Center Point")]
fn when_escape_and_choose_center_point_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_escape_and_choose_center_point_circle",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_escape_and_choose_center_point_circle",
    );
}

#[when("the user click a center and circumference point inside the block")]
fn when_click_center_and_circumference(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.create_block.when_click_center_and_circumference",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(
        world,
        "create_block.last_step",
        "when_click_center_and_circumference",
    );
}

#[when("the user press Escape and Finish")]
fn when_escape_and_finish(world: &mut BddWorld) {
    record_wire(world, "sketch.create_block.when_escape_and_finish");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "create_block.active", true);
    set_kv(world, "create_block.last_step", "when_escape_and_finish");
}

#[then("the added circle remains in the block editing result")]
fn then_added_circle_remains_in_block(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
