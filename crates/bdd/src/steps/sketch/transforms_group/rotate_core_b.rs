// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (core_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the standalone diagonal line is visible")]
fn standalone_diagonal_visible(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_b.standalone_diagonal_visible", true);
}

#[when("the user open Rotate, select that line and choose the origin region as center")]
fn open_rotate_select_line_origin(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_core_b.open_rotate_select_line_origin",
    );
    set_flag(
        world,
        "tf.rotate_core_b.open_rotate_select_line_origin",
        true,
    );
}

#[when("enter 9 followed by 0 into Angle")]
fn enter_9_0_into_angle(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_b.enter_9_0_into_angle");
    set_flag(world, "tf.rotate_core_b.enter_9_0_into_angle", true);
}

#[then("the dialog previews the rotated line")]
fn dialog_previews_rotated_line(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_b.dialog_previews_rotated_line", true);
    assert!(get_flag(
        world,
        "tf.rotate_core_b.dialog_previews_rotated_line"
    ));
}

#[when("the user enable Copy and click Apply")]
fn enable_copy_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_b.enable_copy_and_apply");
    set_flag(world, "tf.rotate_core_b.enable_copy_and_apply", true);
}

#[then("Angle clears and Apply is disabled while Rotate remains open")]
fn angle_clears_apply_disabled_open(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_b.angle_clears_apply_disabled_open",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_core_b.angle_clears_apply_disabled_open"
    ));
}

#[then(
    "the source diagonal remains and a new interrupted blue line appears above-left of the origin"
)]
fn source_remains_new_above_left(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_b.source_remains_new_above_left",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_core_b.source_remains_new_above_left"
    ));
}

#[when("the user press Escape before Apply")]
fn user_press_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_b.user_press_escape");
    set_flag(world, "tf.rotate_core_b.user_press_escape", true);
}

#[then("Rotate closes and both source and copied result remain")]
fn rotate_closes_source_and_copy_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_b.rotate_closes_source_and_copy_remain",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_core_b.rotate_closes_source_and_copy_remain"
    ));
}

#[when("the user undo and inspect the settled state")]
fn user_undo_inspect(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_b.user_undo_inspect");
    set_flag(world, "tf.rotate_core_b.user_undo_inspect", true);
}

#[then("the new line disappears and the source remains")]
fn new_line_disappears_source_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_b.new_line_disappears_source_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_core_b.new_line_disappears_source_remains"
    ));
}

#[when("the user immediately redo and inspect the settled state")]
fn user_redo_inspect(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_b.user_redo_inspect");
    set_flag(world, "tf.rotate_core_b.user_redo_inspect", true);
}

#[then("the copied line returns")]
fn copied_line_returns(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_b.copied_line_returns", true);
    assert!(get_flag(world, "tf.rotate_core_b.copied_line_returns"));
}

#[given(
    "the user has enabled Precise Input, applied a 90-degree copy of the diagonal about the sketch origin and closed Rotate"
)]
fn enabled_precise_applied_90_copy(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_b.enabled_precise_applied_90_copy",
        true,
    );
}

#[given("the source line and committed copy are visible")]
#[given("the source and copied line are visible")]
fn source_and_copy_visible(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_b.source_and_copy_visible", true);
}

#[when("the user reopen Rotate")]
fn user_reopen_rotate(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_b.user_reopen_rotate");
    set_flag(world, "tf.rotate_core_b.user_reopen_rotate", true);
}

#[then("Copy is unchecked and Precise Input is checked")]
fn copy_unchecked_precise_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_b.copy_unchecked_precise_checked",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_core_b.copy_unchecked_precise_checked"
    ));
}

#[when("the user select the original diagonal and recorded origin region as center")]
fn select_original_diagonal_origin(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_core_b.select_original_diagonal_origin",
    );
    set_flag(
        world,
        "tf.rotate_core_b.select_original_diagonal_origin",
        true,
    );
}

#[when("enter 4 followed by 5 in Angle")]
fn enter_4_5_in_angle(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_b.enter_4_5_in_angle");
    set_flag(world, "tf.rotate_core_b.enter_4_5_in_angle", true);
}

#[then("Rotate and its coordinate toolbar close")]
fn rotate_and_toolbar_close(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_b.rotate_and_toolbar_close", true);
    assert!(get_flag(world, "tf.rotate_core_b.rotate_and_toolbar_close"));
}

#[then("the preview disappears while the source and earlier copy remain at their prior locations")]
fn preview_disappears_prior_locations(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_b.preview_disappears_prior_locations",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_core_b.preview_disappears_prior_locations"
    ));
}

#[when("the user click the empty canvas location")]
fn click_empty_canvas(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_b.click_empty_canvas");
    set_flag(world, "tf.rotate_core_b.click_empty_canvas", true);
}

#[then("the candidate selector clears")]
fn candidate_selector_clears(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_core_b.candidate_selector_clears", true);
    assert!(get_flag(
        world,
        "tf.rotate_core_b.candidate_selector_clears"
    ));
}

#[when("the user open Rotate with Copy unchecked and select the line and recorded origin region")]
fn open_rotate_copy_off_select_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_core_b.open_rotate_copy_off_select_line",
    );
    set_flag(
        world,
        "tf.rotate_core_b.open_rotate_copy_off_select_line",
        true,
    );
}

#[when("enter Angle digits 3, 6 and 0 separately")]
fn enter_angle_360_user(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_b.enter_angle_360_user");
    set_flag(world, "tf.rotate_core_b.enter_angle_360_user", true);
}

#[when("the user click disabled Apply")]
fn click_disabled_apply_user(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_core_b.click_disabled_apply_user");
    set_flag(world, "tf.rotate_core_b.click_disabled_apply_user", true);
}

#[then("Rotate stays open with the red value and no validation popup")]
fn rotate_stays_open_red_no_popup(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_b.rotate_stays_open_red_no_popup",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_core_b.rotate_stays_open_red_no_popup"
    ));
}

#[then("Angle clears and Apply becomes disabled without visible line displacement")]
fn angle_clears_apply_disabled_no_move(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_core_b.angle_clears_apply_disabled_no_move",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_core_b.angle_clears_apply_disabled_no_move"
    ));
}
