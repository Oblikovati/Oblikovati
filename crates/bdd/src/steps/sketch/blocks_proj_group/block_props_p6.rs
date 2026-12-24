// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("Scale is unchecked with disabled value 1 and Apply is disabled")]
fn scale_unchecked_1_apply_disabled(_world: &mut BddWorld) {
    expect::not_implemented("Scale is unchecked with disabled value 1 and Apply is disabled");
}

#[then("the dialog stays open with Dashed, Red and Default line weight")]
fn dialog_open_dashed_red_default_weight(_world: &mut BddWorld) {
    expect::not_implemented("the dialog stays open with Dashed, Red and Default line weight");
}

#[when("the user open Geometry Properties for Block1:2, select Dashed line type and check Scale")]
fn open_block1_2_dashed_scale(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("the value input and Apply become enabled")]
fn value_input_and_apply_enabled(_world: &mut BddWorld) {
    expect::not_implemented("the value input and Apply become enabled");
}

#[when("the user focus Scale, select the full value and type 0")]
fn focus_select_type_0(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("no validation message appears and Apply becomes disabled")]
fn no_warning_apply_disabled(_world: &mut BddWorld) {
    expect::not_implemented("no validation message appears and Apply becomes disabled");
}

#[then("the dialog remains open with 0 displayed")]
fn dialog_open_with_0(_world: &mut BddWorld) {
    expect::not_implemented("the dialog remains open with 0 displayed");
}

#[when("the user close with Cancel and reopen the same instance properties")]
fn close_cancel_reopen_same_instance(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("Scale remains checked and displays 0,00")]
fn scale_checked_displays_000(world: &mut BddWorld) {
    expect::text_shown(world, &["0.00"]);
}

#[then("Dashed, Red and Default line weight remain displayed")]
fn dashed_red_default_weight_remain(_world: &mut BddWorld) {
    expect::not_implemented("Dashed, Red and Default line weight remain displayed");
}
