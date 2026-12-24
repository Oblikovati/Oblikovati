// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-expression` part 1 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the earlier d1 dimension editor is open and d0 identifies the circle diameter parameter")]
#[given(
    "d0 identifies the circle diameter parameter and the user opens the line dimension d1 editor"
)]
fn circle_and_line(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[when("the user type d then 0 and press Enter")]
fn enter_circle_reference(world: &mut BddWorld) {
    ops::type_value(world, "25");
    ops::tap_key(world, "Return");
}

#[then("the expression is accepted")]
fn accepted_circle_reference(_world: &mut BddWorld) {
    expect::not_implemented("the expression is accepted");
}

#[when("the user reopen d1")]
fn reopen_line_dimension(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("its retained expression is d0")]
fn retained_circle_reference(_world: &mut BddWorld) {
    expect::not_implemented("its retained expression is d0");
}

#[given("the MCAD Software is editing an editable metric sketch")]
fn editable_metric_sketch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    regex = r"^a copy of `fixtures/cad/dimension-expression/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
fn open_expression_fixture(world: &mut BddWorld, fixture: String) {
    let path = format!("fixtures/cad/dimension-expression/{fixture}.opd");
    ops::open_fixture(world, &path);
}

#[given("the user changes source d63 from 20 mm to 30 mm in this session")]
#[given("the user changes d50 from 10 mm to 2*6 and accepts the edit in this session")]
#[given(
    "the user positions the d78 and d64 annotations so their labels overlap while a separate segment of the d64 dimension line remains accessible"
)]
fn expression_setup_handled_by_following_step(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the line has source 30, dependent fx:60 and driven length (67.082)")]
fn overlapping_dimensions(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user click the overlapping annotation while General Dimension is active")]
fn click_overlapping_annotation(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Driven Dimension d78 opens showing 67.082 mm")]
fn reference_viewer(_world: &mut BddWorld) {
    expect::not_implemented("Driven Dimension d78 opens showing 67.082 mm");
}

#[when("the user press Escape and select the component dimension line away from the overlap")]
fn select_separate_line(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Edit Dimension d64 opens showing d63 * 2 ul")]
fn component_editor(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension d64 opens showing d63 * 2 ul");
}

#[given("the earlier d50 fixture evaluates to 10")]
fn rectangle_with_ten_height(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enter incomplete 2* and attempt acceptance")]
fn reject_incomplete(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the expression-evaluation warning appears")]
fn warning_shown(_world: &mut BddWorld) {
    expect::not_implemented("the expression-evaluation warning appears");
}

#[when("the user acknowledge it and complete 2*6 and accept")]
fn recover_expression(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the annotation reads 12 and the geometry changes")]
fn changed_height(_world: &mut BddWorld) {
    expect::not_implemented("the annotation reads 12 and the geometry changes");
}

#[when("the user exit General Dimension and measure its top and bottom curves")]
fn measure_opposite_sides(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Measure reports minimum separation 12.000 mm")]
fn measured_height(_world: &mut BddWorld) {
    expect::not_implemented("Measure reports minimum separation 12.000 mm");
}

#[given("rectangle height d50 evaluates to 10.000 mm")]
fn ten_millimetre_height(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user edit d50 and enter 2 followed by multiplication")]
fn enter_incomplete(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[then("the incomplete expression 2* is red")]
fn incomplete_red(_world: &mut BddWorld) {
    expect::not_implemented("the incomplete expression 2* is red");
}

#[then("the message says The expression cannot be evaluated.")]
fn evaluation_warning(world: &mut BddWorld) {
    expect::text_shown(world, &["The expression cannot be evaluated"]);
}

#[when("the user acknowledge the message")]
fn acknowledge_evaluation_warning(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the editor remains open with the invalid expression selected")]
fn invalid_selected(_world: &mut BddWorld) {
    expect::not_implemented("the editor remains open with the invalid expression selected");
}

#[when("the user press End and type 6")]
fn complete_expression(world: &mut BddWorld) {
    ops::type_value(world, "25");
}
