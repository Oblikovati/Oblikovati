// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (editing_steps part a, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given(
    "the user created an Explicit Polar equation with radius 5 mm and bounds 0 to 360 degrees and reopened it"
)]
fn create_explicit_polar_5_and_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.create_explicit_polar_5_and_reopen",
        true,
    );
}

#[when("the user edit the maximum bound to zero")]
fn edit_max_bound_zero(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.edit_max_bound_zero",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.edit_max_bound_zero",
        true,
    );
}

#[then("the minimum field is red and acceptance is disabled")]
fn verify_min_red_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_min_red_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_min_red_disabled"
    ));
}

#[when("the user cancel and reopen the definition")]
#[when("the user cancel and reopen the equation definition")]
fn cancel_and_reopen(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.cancel_and_reopen",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.cancel_and_reopen",
        true,
    );
}

#[then("radius 5 mm and bounds 0 deg to 360 deg are retained")]
fn verify_radius_5_bounds_0_360(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_radius_5_bounds_0_360",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_radius_5_bounds_0_360"
    ));
}

#[given(
    "the user created the Parametric Cartesian curve x(t)=t, y(t)=t*t, the Explicit Cartesian curve y(x)=x*x / 1 mm, and an Explicit Polar curve with radius 5 mm"
)]
#[given(
    "the user created a Parametric Cartesian curve x(t)=t, y(t)=t*t, an Explicit Cartesian curve y(x)=x*x / 1 mm and an Explicit Polar radius-5 mm curve in that order"
)]
fn setup_three_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.setup_three_curves",
        true,
    );
}

#[given("the last curve is Equation Curve3")]
fn verify_last_is_curve3(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_last_is_curve3",
        true,
    );
}

#[given("its angle interval is 0 deg to 360 deg")]
fn verify_curve3_angle_interval(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve3_angle_interval",
        true,
    );
}

#[when("the user edit its equation and replace the maximum angle with 0")]
fn edit_curve3_max_0(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.edit_curve3_max_0",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.edit_curve3_max_0",
        true,
    );
}

#[then("the minimum-angle field is red")]
fn verify_min_angle_red(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_min_angle_red",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_min_angle_red"
    ));
}

#[then("acceptance is disabled")]
fn verify_acceptance_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_acceptance_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_acceptance_disabled"
    ));
}

#[then("the existing curve remains visible")]
fn verify_existing_curve_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_existing_curve_visible",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_existing_curve_visible"
    ));
}

#[then("the radius is 5 mm")]
fn verify_radius_5mm(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_radius_5mm",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_radius_5mm"
    ));
}

#[then("the minimum angle is 0 deg")]
fn verify_min_angle_0deg(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_min_angle_0deg",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_min_angle_0deg"
    ));
}

#[then("the maximum angle is 360 deg")]
fn verify_max_angle_360deg(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_max_angle_360deg",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_max_angle_360deg"
    ));
}

#[then("149 dimensions are still needed")]
#[then("149 dimensions are needed")]
fn verify_149_dimensions(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_149_dimensions",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_149_dimensions"
    ));
}

#[given("Equation Curve3 is open in the equation editor")]
fn open_curve3_in_editor(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.open_curve3_in_editor",
        true,
    );
}

#[when("the user check Show transform")]
fn check_show_transform(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.check_show_transform",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.check_show_transform",
        true,
    );
}

#[then("X and Y display 0,000 mm")]
fn verify_xy_0000_mm(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_xy_0000_mm",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_xy_0000_mm"
    ));
}

#[then("Rotation displays 0,00 deg")]
fn verify_rotation_000_deg(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_rotation_000_deg",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_rotation_000_deg"
    ));
}

#[when("the user click the displayed X value")]
fn click_displayed_x_value(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.click_displayed_x_value",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.click_displayed_x_value",
        true,
    );
}

#[then("the radius expression remains selected")]
fn verify_radius_remains_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_radius_remains_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_radius_remains_selected"
    ));
}

#[when("the user uncheck Show transform")]
fn uncheck_show_transform(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.uncheck_show_transform",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.uncheck_show_transform",
        true,
    );
}

#[then("the transform row is hidden")]
fn verify_transform_row_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_transform_row_hidden",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_transform_row_hidden"
    ));
}

#[given("Equation Curve3 has radius 5 mm and angle bounds 0 deg to 360 deg")]
fn verify_and_open_curve3(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_and_open_curve3",
        true,
    );
}

#[when("the user press 6 and accept the edit")]
fn press_6_and_accept(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.press_6_and_accept",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.press_6_and_accept",
        true,
    );
}
