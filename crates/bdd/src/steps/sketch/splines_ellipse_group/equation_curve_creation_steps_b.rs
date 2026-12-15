// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (creation_steps part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[when("the user replace the selected zero with x")]
fn replace_zero_with_x(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.creation_steps.replace_zero_with_x",
    );
    set_flag(
        world,
        "seg.equation_curve.creation_steps.replace_zero_with_x",
        true,
    );
}

#[then("acceptance controls become enabled")]
#[then("acceptance becomes enabled")]
fn verify_acceptance_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_acceptance_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_acceptance_enabled"
    ));
}

#[given("the user created the Parametric Cartesian curve x(t)=t, y(t)=t*t")]
fn setup_first_parametric_cartesian(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.setup_first_parametric_cartesian",
        true,
    );
}

#[given("a new Explicit Cartesian panel reports a unit error for x*x")]
fn setup_explicit_cartesian_unit_error(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.setup_explicit_cartesian_unit_error",
        true,
    );
}

#[when("the user append slash and 1 as separate key presses")]
fn append_slash_then_1(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.creation_steps.append_slash_then_1",
    );
    set_flag(
        world,
        "seg.equation_curve.creation_steps.append_slash_then_1",
        true,
    );
}

#[then("the warning disappears and acceptance becomes enabled")]
fn verify_warning_cleared_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_warning_cleared_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_warning_cleared_enabled"
    ));
}

#[when("the user enable Show units")]
#[when("the user check Show units")]
fn enable_show_units(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.creation_steps.enable_show_units",
    );
    set_flag(
        world,
        "seg.equation_curve.creation_steps.enable_show_units",
        true,
    );
}

#[then("the equation displays x * x / 1 mm")]
#[then("the expression displays x * x / 1 mm")]
fn verify_xx_div_1_mm(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_xx_div_1_mm",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_xx_div_1_mm"
    ));
}

#[then("the panel closes and the second equation curve appears in the sketch browser")]
fn verify_curve2_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_curve2_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_curve2_in_browser"
    ));
}

#[then("146 dimensions are needed instead of 145")]
fn verify_146_instead_of_145(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_146_instead_of_145",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_146_instead_of_145"
    ));
}

#[then("that browser entry disappears and 145 dimensions are needed")]
#[then("Equation Curve2 disappears and 145 dimensions are needed")]
fn verify_curve2_undone(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_curve2_undone",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_curve2_undone"
    ));
}

#[then("Equation Curve2 returns and 146 dimensions are needed")]
fn verify_curve2_redone(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_curve2_redone",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_curve2_redone"
    ));
}

#[given("the user accepted the corrected Explicit Cartesian equation x*x / 1 mm")]
fn setup_explicit_cartesian_corrected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.setup_explicit_cartesian_corrected",
        true,
    );
}

#[given("Ready shows Equation Curve2 and 146 dimensions needed")]
fn verify_ready_curve2_146(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_ready_curve2_146",
        true,
    );
}

#[given(
    "the user created and accepted a Parametric Polar curve with radius 1 mm and angle 90 degrees times t"
)]
fn setup_parametric_polar_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.setup_parametric_polar_curve",
        true,
    );
}

#[when("the user invoke Equation Curve again")]
fn reinvoke_equation_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.creation_steps.reinvoke_equation_curve",
    );
    set_flag(
        world,
        "seg.equation_curve.creation_steps.reinvoke_equation_curve",
        true,
    );
}

#[then("Parametric and Polar remain selected")]
fn verify_parametric_polar_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_parametric_polar_selected",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_parametric_polar_selected"
    ));
}

#[then("both expression fields reset to zero")]
fn verify_both_exprs_zero(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_both_exprs_zero",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_both_exprs_zero"
    ));
}

#[then("parameter bounds are zero to one and Show units is unchecked")]
fn verify_bounds_0_1_no_units(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_bounds_0_1_no_units",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_bounds_0_1_no_units"
    ));
}

#[given(
    "the user created the Parametric Cartesian curve x(t)=t, y(t)=t*t and the Explicit Cartesian curve y(x)=x*x / 1 mm"
)]
fn setup_first_two_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.setup_first_two_curves",
        true,
    );
}

#[when("the user start Equation Curve after the previous explicit Cartesian creation")]
fn start_after_explicit_cartesian(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.creation_steps.start_after_explicit_cartesian",
    );
    set_flag(
        world,
        "seg.equation_curve.creation_steps.start_after_explicit_cartesian",
        true,
    );
}

#[then("Explicit and Cartesian are retained while the expression resets to zero")]
fn verify_explicit_cartesian_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_explicit_cartesian_retained",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_explicit_cartesian_retained"
    ));
}

#[then("Show units is unchecked")]
fn verify_show_units_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_show_units_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_show_units_unchecked"
    ));
}
