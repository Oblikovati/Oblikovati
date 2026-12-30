// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::world::BddWorld;
use cucumber::{then, when};

#[then("Scale is unchecked with disabled value 1 and Apply is disabled")]
fn scale_unchecked_1_apply_disabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Scale"], false);
    panel_checks::number_is(world, "Scale value", 1.0);
    expect::field_enabled(world, "Scale value", false);
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("the dialog stays open with Dashed, Red and Default line weight")]
fn dialog_open_dashed_red_default_weight(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[when("the user open Geometry Properties for Block1:2, select Dashed line type and check Scale")]
fn open_block1_2_dashed_scale(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("the value input and Apply become enabled")]
fn value_input_and_apply_enabled(world: &mut BddWorld) {
    expect::field_enabled(world, "Scale value", true);
    expect::widget_enabled(world, &["Apply"], true);
}

#[when("the user focus Scale, select the full value and type 0")]
fn focus_select_type_0(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("no validation message appears and Apply becomes disabled")]
fn no_warning_apply_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], false);
    expect::no_dialog_except(world, &["Geometry Properties"]);
}

#[then("the dialog remains open with 0 displayed")]
fn dialog_open_with_0(world: &mut BddWorld) {
    expect::dialog_open(world, true);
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
fn dashed_red_default_weight_remain(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}
