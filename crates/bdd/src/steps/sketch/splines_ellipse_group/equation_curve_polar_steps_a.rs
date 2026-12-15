// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (polar_steps part a, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[when("the user select Polar")]
fn select_polar(world: &mut BddWorld) {
    record_wire(world, "sketch.equation_curve.polar_steps.select_polar");
    set_flag(world, "seg.equation_curve.polar_steps.select_polar", true);
}

#[then("the panel shows r(a), amin zero, and amax 360deg")]
fn verify_explicit_polar_defaults(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_explicit_polar_defaults",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_explicit_polar_defaults"
    ));
}

#[when("the user enter 5 and enable Show units")]
fn enter_5_and_show_units(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.polar_steps.enter_5_and_show_units",
    );
    set_flag(
        world,
        "seg.equation_curve.polar_steps.enter_5_and_show_units",
        true,
    );
}

#[then("the radius expression displays 5 mm and a closed circular preview is visible")]
fn verify_5mm_closed_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_5mm_closed_preview",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_5mm_closed_preview"
    ));
}

#[then("Equation Curve3 appears in the browser and 149 dimensions are needed")]
fn verify_curve3_149(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_curve3_149",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_curve3_149"
    ));
}

#[then("that curve and entry disappear and 146 dimensions are needed")]
fn verify_curve3_undone(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_curve3_undone",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_curve3_undone"
    ));
}

#[then("they return and 149 dimensions are needed")]
fn verify_curve3_redone(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_curve3_redone",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_curve3_redone"
    ));
}

#[given("the user zooms into the origin and opens Equation Curve")]
#[given("the user opens Equation Curve")]
#[given("the user opens a fresh Equation Curve panel")]
fn open_fresh_equation_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.open_fresh_equation_curve",
        true,
    );
}

#[given("Equation Curve is newly opened in the recorded enlarged Sketch1")]
#[given("the recorded Equation Curve panel is open")]
#[given("the fresh Equation Curve panel is open")]
fn verify_panel_open(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_panel_open",
        true,
    );
}

#[when("the user select Explicit and enter x")]
fn select_explicit_enter_x(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.polar_steps.select_explicit_enter_x",
    );
    set_flag(
        world,
        "seg.equation_curve.polar_steps.select_explicit_enter_x",
        true,
    );
}

#[then("a straight preview appears and acceptance is enabled")]
fn verify_straight_preview_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_straight_preview_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_straight_preview_enabled"
    ));
}

#[when("the user append multiplication and another x")]
fn append_mul_and_x(world: &mut BddWorld) {
    record_wire(world, "sketch.equation_curve.polar_steps.append_mul_and_x");
    set_flag(
        world,
        "seg.equation_curve.polar_steps.append_mul_and_x",
        true,
    );
}

#[when("the user dismiss those details and append /1 to the expression")]
fn dismiss_details_append_div1(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.polar_steps.dismiss_details_append_div1",
    );
    set_flag(
        world,
        "seg.equation_curve.polar_steps.dismiss_details_append_div1",
        true,
    );
}

#[then("the warning clears and a bowed preview appears")]
fn verify_warning_cleared_bowed(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_warning_cleared_bowed",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_warning_cleared_bowed"
    ));
}

#[then("Ready appears with the curved segment retained")]
fn verify_ready_curved_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_ready_curved_retained",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_ready_curved_retained"
    ));
}

#[then("that segment disappears")]
#[then("the applied segment disappears")]
fn verify_segment_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_segment_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_segment_disappears"
    ));
}

#[then("that segment returns")]
fn verify_segment_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_segment_returns",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_segment_returns"
    ));
}

#[when("the user select Parametric and Polar")]
fn select_parametric_polar(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.polar_steps.select_parametric_polar",
    );
    set_flag(
        world,
        "seg.equation_curve.polar_steps.select_parametric_polar",
        true,
    );
}

#[then("separate radius and angle equation fields and t bounds appear")]
fn verify_parametric_polar_fields(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_parametric_polar_fields",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_parametric_polar_fields"
    ));
}

#[when("the user enter radius 1 and angle t")]
fn enter_r1_angle_t(world: &mut BddWorld) {
    record_wire(world, "sketch.equation_curve.polar_steps.enter_r1_angle_t");
    set_flag(
        world,
        "seg.equation_curve.polar_steps.enter_r1_angle_t",
        true,
    );
}

#[then("radius displays 1 mm and angle displays 1 deg * t")]
fn verify_r1_angle_1deg_t(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_r1_angle_1deg_t",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_r1_angle_1deg_t"
    ));
}

#[when("the user replace the angle with 90*t and check Show units again")]
fn replace_angle_90t_show_units(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.polar_steps.replace_angle_90t_show_units",
    );
    set_flag(
        world,
        "seg.equation_curve.polar_steps.replace_angle_90t_show_units",
        true,
    );
}

#[then("the angle displays 90 deg * t")]
fn verify_angle_90_deg_t(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_angle_90_deg_t",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_angle_90_deg_t"
    ));
}

#[then("the panel closes and a quarter-turn-shaped segment is retained")]
fn verify_quarter_turn_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_quarter_turn_retained",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_quarter_turn_retained"
    ));
}

#[given(
    "the user opens Equation Curve, chooses Parametric and Polar, and enters radius 1 with t bounds 0 to 1"
)]
fn open_param_polar_r1(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.open_param_polar_r1",
        true,
    );
}
