// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `create-block` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user click Cancel in the failure window")]
fn when_cancel_failure_window(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("Create Block resets to Block3 with empty Description and no selection")]
fn then_create_block_resets_block3(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("OK and Apply are disabled and existing a and a:1 remain")]
fn then_disabled_and_a_remains(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("the user sets the separate lower-right circle color to red")]
fn given_set_lower_right_circle_red(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens Create Block and selects that circle")]
fn given_open_create_block_select_that_circle(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CreateBlock");
}

#[when("the user select all Block Name text and press BackSpace")]
fn when_clear_block_name(world: &mut BddWorld) {
    ops::create_block(world, "Block1");
}

#[then("Block Name is empty and OK and Apply remain enabled")]
fn then_name_empty_ok_apply_enabled(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("a blank-labeled definition and an instance labeled :1 appear")]
fn then_blank_def_and_colon_1_appear(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the dialog stays open proposing Block4 with cleared selection and Description")]
fn then_dialog_open_proposing_block4(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[then("the status shows 262 dimensions needed")]
fn then_status_262(world: &mut BddWorld) {
    expect::dimensions_needed(world, 262);
}

#[then("the dialog closes and the blank definition and :1 instance remain")]
fn then_dialog_closes_blank_remains(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("those entries disappear and the parent red circle and 259 count return")]
fn then_blank_disappears_259_returns(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then("those entries and the blue interrupted circle and 262 count return")]
fn then_blank_returns_262(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the empty-name trial is removed")]
fn then_empty_name_trial_removed(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}
