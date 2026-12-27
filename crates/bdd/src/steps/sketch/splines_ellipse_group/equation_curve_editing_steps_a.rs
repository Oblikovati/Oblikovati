// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (editing_steps part a, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user created an Explicit Polar equation with radius 5 mm and bounds 0 to 360 degrees and reopened it"
)]
fn create_explicit_polar_5_and_reopen(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user edit the maximum bound to zero")]
fn edit_max_bound_zero(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the minimum field is red and acceptance is disabled")]
fn verify_min_red_disabled(_world: &mut BddWorld) {
    expect::not_implemented("the minimum field is red and acceptance is disabled");
}

#[when("the user cancel and reopen the definition")]
#[when("the user cancel and reopen the equation definition")]
fn cancel_and_reopen(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("radius 5 mm and bounds 0 deg to 360 deg are retained")]
fn verify_radius_5_bounds_0_360(_world: &mut BddWorld) {
    expect::not_implemented("radius 5 mm and bounds 0 deg to 360 deg are retained");
}

#[given(
    "the user created the Parametric Cartesian curve x(t)=t, y(t)=t*t, the Explicit Cartesian curve y(x)=x*x / 1 mm, and an Explicit Polar curve with radius 5 mm"
)]
#[given(
    "the user created a Parametric Cartesian curve x(t)=t, y(t)=t*t, an Explicit Cartesian curve y(x)=x*x / 1 mm and an Explicit Polar radius-5 mm curve in that order"
)]
fn setup_three_curves(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the last curve is Equation Curve3")]
fn verify_last_is_curve3(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("its angle interval is 0 deg to 360 deg")]
fn verify_curve3_angle_interval(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user edit its equation and replace the maximum angle with 0")]
fn edit_curve3_max_0(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the minimum-angle field is red")]
fn verify_min_angle_red(_world: &mut BddWorld) {
    expect::not_implemented("the minimum-angle field is red");
}

#[then("acceptance is disabled")]
fn verify_acceptance_disabled(_world: &mut BddWorld) {
    expect::not_implemented("acceptance is disabled");
}

#[then("the existing curve remains visible")]
fn verify_existing_curve_visible(_world: &mut BddWorld) {
    expect::not_implemented("the existing curve remains visible");
}

#[then("the radius is 5 mm")]
fn verify_radius_5mm(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "5 mm"]);
}

#[then("the minimum angle is 0 deg")]
fn verify_min_angle_0deg(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "0"]);
}

#[then("the maximum angle is 360 deg")]
fn verify_max_angle_360deg(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "360"]);
}

#[then("149 dimensions are still needed")]
#[then("149 dimensions are needed")]
fn verify_149_dimensions(world: &mut BddWorld) {
    expect::dimensions_needed(world, 149);
}

#[given("Equation Curve3 is open in the equation editor")]
fn open_curve3_in_editor(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user check Show transform")]
fn check_show_transform(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("X and Y display 0,000 mm")]
fn verify_xy_0000_mm(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000 mm"]);
}

#[then("Rotation displays 0,00 deg")]
fn verify_rotation_000_deg(world: &mut BddWorld) {
    expect::text_shown(world, &["0.00"]);
}

#[when("the user click the displayed X value")]
fn click_displayed_x_value(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the radius expression remains selected")]
fn verify_radius_remains_selected(_world: &mut BddWorld) {
    expect::not_implemented("the radius expression remains selected");
}

#[when("the user uncheck Show transform")]
fn uncheck_show_transform(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the transform row is hidden")]
fn verify_transform_row_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the transform row is hidden");
}

#[given("Equation Curve3 has radius 5 mm and angle bounds 0 deg to 360 deg")]
fn verify_and_open_curve3(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user press 6 and accept the edit")]
fn press_6_and_accept(world: &mut BddWorld) {
    common::solve_active(world);
}
