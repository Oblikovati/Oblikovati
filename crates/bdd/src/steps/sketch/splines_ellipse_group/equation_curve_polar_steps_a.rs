// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (polar_steps part a, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user select Polar")]
fn select_polar(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the panel shows r(a), amin zero, and amax 360deg")]
fn verify_explicit_polar_defaults(_world: &mut BddWorld) {
    expect::not_implemented("the panel shows r(a), amin zero, and amax 360deg");
}

#[when("the user enter 5 and enable Show units")]
fn enter_5_and_show_units(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the radius expression displays 5 mm and a closed circular preview is visible")]
fn verify_5mm_closed_preview(_world: &mut BddWorld) {
    expect::not_implemented(
        "the radius expression displays 5 mm and a closed circular preview is visible",
    );
}

#[then("Equation Curve3 appears in the browser and 149 dimensions are needed")]
fn verify_curve3_149(world: &mut BddWorld) {
    expect::browser_rows(world, &["Equation Curve3"], true);
    expect::dimensions_needed(world, 149);
}

#[then("that curve and entry disappear and 146 dimensions are needed")]
fn verify_curve3_undone(_world: &mut BddWorld) {
    expect::not_implemented("that curve and entry disappear and 146 dimensions are needed");
}

#[then("they return and 149 dimensions are needed")]
fn verify_curve3_redone(_world: &mut BddWorld) {
    expect::not_implemented("they return and 149 dimensions are needed");
}

#[given("the user zooms into the origin and opens Equation Curve")]
#[given("the user opens Equation Curve")]
#[given("the user opens a fresh Equation Curve panel")]
fn open_fresh_equation_curve(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("Equation Curve is newly opened in the recorded enlarged Sketch1")]
#[given("the recorded Equation Curve panel is open")]
#[given("the fresh Equation Curve panel is open")]
fn verify_panel_open(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user select Explicit and enter x")]
fn select_explicit_enter_x(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("a straight preview appears and acceptance is enabled")]
fn verify_straight_preview_enabled(_world: &mut BddWorld) {
    expect::not_implemented("a straight preview appears and acceptance is enabled");
}

#[when("the user append multiplication and another x")]
fn append_mul_and_x(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("the user dismiss those details and append /1 to the expression")]
fn dismiss_details_append_div1(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the warning clears and a bowed preview appears")]
fn verify_warning_cleared_bowed(_world: &mut BddWorld) {
    expect::not_implemented("the warning clears and a bowed preview appears");
}

#[then("Ready appears with the curved segment retained")]
fn verify_ready_curved_retained(_world: &mut BddWorld) {
    expect::not_implemented("Ready appears with the curved segment retained");
}

#[then("that segment disappears")]
#[then("the applied segment disappears")]
fn verify_segment_disappears(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("that segment returns")]
fn verify_segment_returns(_world: &mut BddWorld) {
    expect::not_implemented("that segment returns");
}

#[when("the user select Parametric and Polar")]
fn select_parametric_polar(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("separate radius and angle equation fields and t bounds appear")]
fn verify_parametric_polar_fields(_world: &mut BddWorld) {
    expect::not_implemented("separate radius and angle equation fields and t bounds appear");
}

#[when("the user enter radius 1 and angle t")]
fn enter_r1_angle_t(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("radius displays 1 mm and angle displays 1 deg * t")]
fn verify_r1_angle_1deg_t(_world: &mut BddWorld) {
    expect::not_implemented("radius displays 1 mm and angle displays 1 deg * t");
}

#[when("the user replace the angle with 90*t and check Show units again")]
fn replace_angle_90t_show_units(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the angle displays 90 deg * t")]
fn verify_angle_90_deg_t(_world: &mut BddWorld) {
    expect::not_implemented("the angle displays 90 deg * t");
}

#[then("the panel closes and a quarter-turn-shaped segment is retained")]
fn verify_quarter_turn_retained(_world: &mut BddWorld) {
    expect::not_implemented("the panel closes and a quarter-turn-shaped segment is retained");
}

#[given(
    "the user opens Equation Curve, chooses Parametric and Polar, and enters radius 1 with t bounds 0 to 1"
)]
fn open_param_polar_r1(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}
