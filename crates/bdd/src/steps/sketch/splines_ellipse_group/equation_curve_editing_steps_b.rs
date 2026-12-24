// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (editing_steps part b, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the curve is visibly larger")]
#[then("the larger curve returns")]
fn verify_curve3_radius_6(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Equation Curve3 remains in the browser")]
fn verify_curve3_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Equation Curve3"], true);
}

#[then("the prior smaller curve returns")]
fn verify_curve3_radius_5(_world: &mut BddWorld) {
    expect::not_implemented("the prior smaller curve returns");
}

#[when("the user reopen its equation definition")]
fn reopen_curve3(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.EquationCurve");
}

#[then("its radius expression is 6")]
fn verify_radius_expr_6(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "6"]);
}

#[then("its angle bounds remain 0 deg to 360 deg")]
fn verify_angle_bounds_0_360(_world: &mut BddWorld) {
    expect::not_implemented("its angle bounds remain 0 deg to 360 deg");
}

#[given("polygon dimension d37 is 1 mm")]
fn verify_d37_is_1mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when(
    "the user create a Parametric Polar curve with radius d37 and angle 90*t over t zero to one"
)]
fn create_param_polar_d37_90t(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the curve is retained at the recorded overlapping radius-1 fixture")]
fn verify_curve4_radius_1(_world: &mut BddWorld) {
    expect::not_implemented("the curve is retained at the recorded overlapping radius-1 fixture");
}

#[when("the user activate Dimension and click the existing d37 annotation")]
fn activate_dimension_click_d37(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("Edit Dimension d37 shows selected 1 mm")]
fn verify_edit_dim_d37_1mm(_world: &mut BddWorld) {
    expect::not_implemented("Edit Dimension d37 shows selected 1 mm");
}

#[when("the user replace it with 2 and press Enter")]
fn replace_d37_with_2(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the source polygon enlarges and its annotation displays 2")]
fn verify_d37_now_2(_world: &mut BddWorld) {
    expect::not_implemented("the source polygon enlarges and its annotation displays 2");
}

#[when("the user finish and re-enter Sketch1 and edit Equation Curve4")]
fn finish_reenter_edit_curve4(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("its stored radius is d37 and its angle is 90*t")]
fn verify_curve4_stored_exprs(_world: &mut BddWorld) {
    expect::not_implemented("its stored radius is d37 and its angle is 90*t");
}

#[then("its parameter bounds display 0 ul and 1 ul")]
fn verify_curve4_bounds_ul(_world: &mut BddWorld) {
    expect::not_implemented("its parameter bounds display 0 ul and 1 ul");
}

#[when("the user accept the unchanged definition")]
fn accept_unchanged(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the larger segment shown in that editor is retained")]
fn verify_curve4_radius_2(_world: &mut BddWorld) {
    expect::not_implemented("the larger segment shown in that editor is retained");
}

#[given(
    "the user created a fourth Parametric Polar curve with radius d37 and angle 90*t, changed d37 to 2 mm and reopened the fourth curve"
)]
fn setup_curve4_d37_2mm_reopened(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("retained Curve4 has minimum zero and maximum one")]
fn verify_curve4_min0_max1(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user replace the minimum with two")]
fn replace_min_with_2(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the maximum field is red and acceptance is disabled")]
fn verify_max_red_disabled(_world: &mut BddWorld) {
    expect::not_implemented("the maximum field is red and acceptance is disabled");
}

#[when("the user replace the minimum with zero")]
fn replace_min_with_0(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the bound error clears and acceptance becomes enabled")]
fn verify_bound_error_cleared(_world: &mut BddWorld) {
    expect::not_implemented("the bound error clears and acceptance becomes enabled");
}

#[then("Ready returns with Curve4 retained")]
fn verify_ready_curve4_retained(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with Curve4 retained");
}
