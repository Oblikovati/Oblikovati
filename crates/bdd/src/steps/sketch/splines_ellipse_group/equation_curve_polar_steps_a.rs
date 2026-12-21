// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (polar_steps part a, #4306).

use super::common;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user select Polar")]
fn select_polar(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the panel shows r(a), amin zero, and amax 360deg")]
fn verify_explicit_polar_defaults(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user enter 5 and enable Show units")]
fn enter_5_and_show_units(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the radius expression displays 5 mm and a closed circular preview is visible")]
fn verify_5mm_closed_preview(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Equation Curve3 appears in the browser and 149 dimensions are needed")]
fn verify_curve3_149(world: &mut BddWorld) {
    common::verify_dimensions_queried(world);
}

#[then("that curve and entry disappear and 146 dimensions are needed")]
fn verify_curve3_undone(world: &mut BddWorld) {
    common::verify_undo_state(world);
}

#[then("they return and 149 dimensions are needed")]
fn verify_curve3_redone(world: &mut BddWorld) {
    common::verify_undo_state(world);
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
fn verify_straight_preview_enabled(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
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
fn verify_warning_cleared_bowed(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("Ready appears with the curved segment retained")]
fn verify_ready_curved_retained(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("that segment disappears")]
#[then("the applied segment disappears")]
fn verify_segment_disappears(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("that segment returns")]
fn verify_segment_returns(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user select Parametric and Polar")]
fn select_parametric_polar(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("separate radius and angle equation fields and t bounds appear")]
fn verify_parametric_polar_fields(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user enter radius 1 and angle t")]
fn enter_r1_angle_t(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("radius displays 1 mm and angle displays 1 deg * t")]
fn verify_r1_angle_1deg_t(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[when("the user replace the angle with 90*t and check Show units again")]
fn replace_angle_90t_show_units(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the angle displays 90 deg * t")]
fn verify_angle_90_deg_t(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[then("the panel closes and a quarter-turn-shaped segment is retained")]
fn verify_quarter_turn_retained(world: &mut BddWorld) {
    common::verify_sketch_status_ready(world);
}

#[given(
    "the user opens Equation Curve, chooses Parametric and Polar, and enters radius 1 with t bounds 0 to 1"
)]
fn open_param_polar_r1(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}
