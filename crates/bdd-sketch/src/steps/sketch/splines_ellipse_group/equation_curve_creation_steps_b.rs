// SPDX-License-Identifier: GPL-2.0-only
//! Explicit equation curves, their units and their history (equation-curve-03 to -06, -12) (#4306, #4430).

use super::{
    common,
    equation_curve_creation_steps_a::EXPLICIT_FIELD,
    equation_tool::{self, EXPLICIT, PARAMETRIC, QUARTER, UNITS},
};
use crate::{
    steps::{drawing::panel_fields::enter_text, expect},
    world::BddWorld,
};
use cucumber::{given, then, when};

const SECOND: &str = "Equation Curve2";

#[when("the user replace the selected zero with x")]
fn replace_zero(world: &mut BddWorld) {
    expect::field_value(world, EXPLICIT_FIELD, "0");
    enter_text(world, EXPLICIT_FIELD, "x");
}

#[then("acceptance controls become enabled")]
#[then("acceptance becomes enabled")]
fn acceptance_enabled(world: &mut BddWorld) {
    equation_tool::can_accept(world, true);
}

#[given("the user created the Parametric Cartesian curve x(t)=t, y(t)=t*t")]
fn first_curve(world: &mut BddWorld) {
    equation_tool::create(world, &PARAMETRIC);
}

#[given("a new Explicit Cartesian panel reports a unit error for x*x")]
fn unit_error(world: &mut BddWorld) {
    equation_tool::open(world);
    equation_tool::choose(world, &EXPLICIT.form);
    enter_text(world, EXPLICIT_FIELD, "x*x");
    equation_tool::can_accept(world, false);
}

#[when("the user append slash and 1 as separate key presses")]
fn append_slash_and_one(world: &mut BddWorld) {
    for key in ["/", "1"] {
        common::type_value(world, key);
    }
}

#[then("the warning disappears and acceptance becomes enabled")]
fn warning_cleared(world: &mut BddWorld) {
    expect::text_absent(world, &["Equation warning"]);
    equation_tool::can_accept(world, true);
}

#[when("the user enable Show units")]
#[when("the user check Show units")]
fn show_units(world: &mut BddWorld) {
    common::click_ui(world, UNITS);
    expect::widget_checked(world, &[UNITS], true);
}

#[then("the equation displays x * x / 1 mm")]
#[then("the expression displays x * x / 1 mm")]
fn equation_with_units(world: &mut BddWorld) {
    expect::field_value(world, EXPLICIT_FIELD, "x * x / 1 mm");
}

#[then("the panel closes and the second equation curve appears in the sketch browser")]
fn second_curve_in_browser(world: &mut BddWorld) {
    equation_tool::is_open(world, false);
    equation_tool::is_added(world);
    expect::browser_rows(world, &[SECOND], true);
}

#[then("146 dimensions are needed instead of 145")]
fn needs_146(world: &mut BddWorld) {
    expect::dimensions_needed(world, 146);
}

#[then("that browser entry disappears and 145 dimensions are needed")]
#[then("Equation Curve2 disappears and 145 dimensions are needed")]
fn second_curve_undone(world: &mut BddWorld) {
    expect::browser_rows(world, &[SECOND], false);
    expect::dimensions_needed(world, 145);
    equation_tool::is_at(world, 1);
}

#[then("Equation Curve2 returns and 146 dimensions are needed")]
fn second_curve_redone(world: &mut BddWorld) {
    expect::browser_rows(world, &[SECOND], true);
    needs_146(world);
    equation_tool::is_at(world, 0);
}

#[given("the user accepted the corrected Explicit Cartesian equation x*x / 1 mm")]
fn second_curve(world: &mut BddWorld) {
    equation_tool::create(world, &EXPLICIT);
}

#[given("Ready shows Equation Curve2 and 146 dimensions needed")]
fn ready_with_second_curve(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::browser_rows(world, &[SECOND], true);
    needs_146(world);
}

#[given(
    "the user created and accepted a Parametric Polar curve with radius 1 mm and angle 90 degrees times t"
)]
fn quarter_curve(world: &mut BddWorld) {
    equation_tool::create(world, &QUARTER);
}

#[when("the user invoke Equation Curve again")]
#[when("the user start Equation Curve after the previous explicit Cartesian creation")]
fn start_again(world: &mut BddWorld) {
    equation_tool::open(world);
}

#[then("Parametric and Polar remain selected")]
fn parametric_polar_kept(world: &mut BddWorld) {
    equation_tool::has_form(world, &QUARTER.form);
}

#[then("both expression fields reset to zero")]
fn polar_fields_are_zero(world: &mut BddWorld) {
    for field in ["r(t)", "a(t)"] {
        expect::field_value(world, field, "0");
    }
}

#[then("parameter bounds are zero to one and Show units is unchecked")]
fn bounds_and_units(world: &mut BddWorld) {
    expect::field_value(world, "tmin", "0");
    expect::field_value(world, "tmax", "1");
    units_off(world);
}

#[given(
    "the user created the Parametric Cartesian curve x(t)=t, y(t)=t*t and the Explicit Cartesian curve y(x)=x*x / 1 mm"
)]
fn first_two_curves(world: &mut BddWorld) {
    equation_tool::create(world, &PARAMETRIC);
    equation_tool::create(world, &EXPLICIT);
}

#[then("Explicit and Cartesian are retained while the expression resets to zero")]
fn explicit_kept(world: &mut BddWorld) {
    equation_tool::has_form(world, &EXPLICIT.form);
    expect::field_value(world, EXPLICIT_FIELD, "0");
}

#[then("Show units is unchecked")]
fn units_off(world: &mut BddWorld) {
    expect::widget_checked(world, &[UNITS], false);
}
