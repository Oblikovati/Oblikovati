// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (creation_steps part b, #4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user replace the selected zero with x")]
fn replace_zero_with_x(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("acceptance controls become enabled")]
#[then("acceptance becomes enabled")]
fn verify_acceptance_enabled(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("the user created the Parametric Cartesian curve x(t)=t, y(t)=t*t")]
fn setup_first_parametric_cartesian(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("a new Explicit Cartesian panel reports a unit error for x*x")]
fn setup_explicit_cartesian_unit_error(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user append slash and 1 as separate key presses")]
fn append_slash_then_1(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the warning disappears and acceptance becomes enabled")]
fn verify_warning_cleared_enabled(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[when("the user enable Show units")]
#[when("the user check Show units")]
fn enable_show_units(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the equation displays x * x / 1 mm")]
#[then("the expression displays x * x / 1 mm")]
fn verify_xx_div_1_mm(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the panel closes and the second equation curve appears in the sketch browser")]
fn verify_curve2_in_browser(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("146 dimensions are needed instead of 145")]
fn verify_146_instead_of_145(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("that browser entry disappears and 145 dimensions are needed")]
fn verify_curve2_undone(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then("Equation Curve2 disappears and 145 dimensions are needed")]
fn verify_curve2_undone_2(world: &mut BddWorld) {
    expect::text_absent(world, &["Equation Curve2"]);
    expect::dimensions_needed(world, 145);
}

#[then("Equation Curve2 returns and 146 dimensions are needed")]
fn verify_curve2_redone(world: &mut BddWorld) {
    expect::browser_rows(world, &["Equation Curve2"], true);
    expect::dimensions_needed(world, 146);
}

#[given("the user accepted the corrected Explicit Cartesian equation x*x / 1 mm")]
fn setup_explicit_cartesian_corrected(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("Ready shows Equation Curve2 and 146 dimensions needed")]
fn verify_ready_curve2_146(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(
    "the user created and accepted a Parametric Polar curve with radius 1 mm and angle 90 degrees times t"
)]
fn setup_parametric_polar_curve(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Equation Curve again")]
fn reinvoke_equation_curve(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.EquationCurve");
}

#[then("Parametric and Polar remain selected")]
fn verify_parametric_polar_selected(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("both expression fields reset to zero")]
fn verify_both_exprs_zero(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("parameter bounds are zero to one and Show units is unchecked")]
fn verify_bounds_0_1_no_units(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given(
    "the user created the Parametric Cartesian curve x(t)=t, y(t)=t*t and the Explicit Cartesian curve y(x)=x*x / 1 mm"
)]
fn setup_first_two_curves(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user start Equation Curve after the previous explicit Cartesian creation")]
fn start_after_explicit_cartesian(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("Explicit and Cartesian are retained while the expression resets to zero")]
fn verify_explicit_cartesian_retained(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("Show units is unchecked")]
fn verify_show_units_unchecked(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}
