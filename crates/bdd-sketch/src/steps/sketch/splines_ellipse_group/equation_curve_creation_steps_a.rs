// SPDX-License-Identifier: GPL-2.0-only
//! Cartesian equation curves in their panel (equation-curve-01 to -03) (#4306, #4430).

use super::{
    common,
    equation_tool::{self, EXPLICIT, PARAMETRIC},
};
use crate::{
    steps::{drawing::panel_fields::enter_text, expect},
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The field of the explicit Cartesian equation, and the window with the details of its error.
pub(super) const EXPLICIT_FIELD: &str = "y(x)";
const WARNING: &str = "Equation warning";
const DETAILS: &str = "Error Details";

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/equation-curve/([^`]+)` is open with Sketch1 being edited$"
)]
fn open_equation_curve_fixture(world: &mut BddWorld, file: String) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/equation-curve/{file}"));
}

#[given("an editable planar sketch and the Equation Curve dialog")]
fn panel_in_sketch(world: &mut BddWorld) {
    equation_tool::open(world);
}

#[given("the user starts Equation Curve and chooses Parametric and Cartesian")]
fn start_parametric_cartesian(world: &mut BddWorld) {
    equation_tool::open(world);
    equation_tool::choose(world, &PARAMETRIC.form);
}

#[given(
    "the creation panel shows Parametric and Cartesian with zero equations and t bounds 0 to 1"
)]
fn parametric_cartesian_defaults(world: &mut BddWorld) {
    equation_tool::has_form(world, &PARAMETRIC.form);
    for (field, value) in [("x(t)", "0"), ("y(t)", "0"), ("tmin", "0"), ("tmax", "1")] {
        expect::field_value(world, field, value);
    }
}

#[when("the user enter x(t)=t and y(t)=t*t using individual key presses")]
fn enter_parametric(world: &mut BddWorld) {
    enter_text(world, "x(t)", "t");
    enter_text(world, "y(t)", "t*t");
}

/// Other tools of the sketch use the same words for their OK button.
#[when("the user click the green check")]
#[when("the user accept with the green check")]
#[when("the user click the green check with bounds zero to one")]
fn click_green_check(world: &mut BddWorld) {
    common::click_ui(world, "OK");
}

#[then("the panel closes and Ready appears with the small curve retained near the origin")]
fn small_curve_is_added(world: &mut BddWorld) {
    equation_tool::is_open(world, false);
    expect::status(world, &["Ready"]);
    equation_tool::is_added(world);
    let [start, end] = equation_tool::ends(world);
    let near = |at: [f64; 2]| at[0].hypot(at[1]) < 0.2;
    assert!(
        near(start) && near(end),
        "curve near the origin: got {start:?} to {end:?} (cm)"
    );
}

#[then(regex = r"^the displayed dimensions needed change from (\d+) to (\d+)$")]
fn needed_dimensions_changed(world: &mut BddWorld, from: i64, to: i64) {
    assert_ne!(from, to, "dimensions needed: expected a change");
    expect::dimensions_needed(world, to);
}

#[given("the user starts Equation Curve, chooses Explicit and Cartesian, and enters x in y(x)")]
fn start_explicit_with_x(world: &mut BddWorld) {
    equation_tool::open(world);
    equation_tool::choose(world, &EXPLICIT.form);
    enter_text(world, EXPLICIT_FIELD, "x");
}

#[given("the Explicit Cartesian panel contains y(x)=x")]
fn explicit_contains_x(world: &mut BddWorld) {
    equation_tool::has_form(world, &EXPLICIT.form);
    expect::field_value(world, EXPLICIT_FIELD, "x");
}

/// The field keeps the focus after the last key, thus the next key goes to the end of its text.
#[when("the user append multiplication")]
fn append_multiplication(world: &mut BddWorld) {
    common::type_value(world, "*");
}

#[then("x* is red and acceptance is disabled")]
#[then("the incomplete expression x* is red and acceptance is disabled")]
fn incomplete_is_red(world: &mut BddWorld) {
    equation_tool::is_refused(world, EXPLICIT_FIELD, "x*");
}

#[when("the user append x")]
fn append_x(world: &mut BddWorld) {
    common::type_value(world, "x");
}

#[then("x*x has a warning and acceptance is disabled")]
#[then("x*x is shown with a warning and acceptance remains disabled")]
#[then("x*x has a units warning and acceptance is disabled")]
#[then("the open panel retains x*x and its warning")]
fn units_warning(world: &mut BddWorld) {
    expect::field_value(world, EXPLICIT_FIELD, "x*x");
    expect::text_shown(world, &[WARNING]);
    equation_tool::can_accept(world, false);
}

#[when("the user click the warning")]
#[when("the user click its warning indicator")]
fn click_warning(world: &mut BddWorld) {
    common::click_ui(world, WARNING);
}

#[then("the separate details window reports expected length units")]
#[then("a separate details window says the expected units are length")]
fn details_name_length(world: &mut BddWorld) {
    expect::text_shown(world, &["expected units", "length"]);
}

#[then("the details report that y(x) contains unit errors and expected units are length")]
fn details_name_equation(world: &mut BddWorld) {
    expect::text_shown(world, &["y(x)", "unit errors"]);
    details_name_length(world);
}

#[when("the user close the details")]
pub(super) fn close_details(world: &mut BddWorld) {
    common::click_ui(world, "Close");
    expect::text_absent(world, &[DETAILS]);
}

#[then("no new curve has been committed")]
fn no_new_curve(world: &mut BddWorld) {
    equation_tool::is_at(world, 0);
}

#[given("the user starts Equation Curve and chooses Cartesian")]
fn start_cartesian(world: &mut BddWorld) {
    equation_tool::open(world);
    equation_tool::choose(world, &["Cartesian"]);
}

#[given("Equation Curve is open in Cartesian mode")]
fn cartesian_is_open(world: &mut BddWorld) {
    equation_tool::is_open(world, true);
    equation_tool::has_form(world, &["Cartesian"]);
}

#[when("the user select Explicit")]
fn select_explicit(world: &mut BddWorld) {
    equation_tool::choose(world, &["Explicit"]);
}

#[then("one y(x) equation and xmin/xmax bounds replace the parametric inputs")]
fn explicit_fields(world: &mut BddWorld) {
    expect::text_shown(world, &[EXPLICIT_FIELD, "xmin", "xmax"]);
    expect::text_absent(world, &["x(t)", "y(t)", "tmin", "tmax"]);
}
