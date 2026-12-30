// SPDX-License-Identifier: GPL-2.0-only
//! Changed and linked equation curves (equation-curve-11, -18, -19) (#4306, #4430).

use super::super::{
    dimensions_group::{annotation, round_tool},
    pick,
};
use super::{
    common,
    equation_tool::{self, LINKED},
};
use crate::{
    steps::{drawing::panel_fields::enter_text, expect},
    world::BddWorld,
};
use cucumber::{given, then, when};

const THIRD: &str = "Equation Curve3";
const FOURTH: &str = "Equation Curve4";
/// The dimension of the polygon in the fixture.
const DIMENSION: &str = "d37";
const LOW: &str = "tmin";
const HIGH: &str = "tmax";

#[then("the curve is visibly larger")]
fn curve_is_larger(world: &mut BddWorld) {
    let before = reach(world);
    equation_tool::last_is_changed(world);
    let after = reach(world);
    // 5 mm to 6 mm
    assert!(
        (after - before - 0.1).abs() < 1.0e-6,
        "radius: {before} then {after} (cm)"
    ); // tol:test
}

/// The distance of the start of the newest curve from the origin, in centimeters.
fn reach(world: &BddWorld) -> f64 {
    let [[x, y], _] = equation_tool::noted_ends(world);
    x.hypot(y)
}

#[then("the larger curve returns")]
fn larger_curve_returns(world: &mut BddWorld) {
    equation_tool::is_at(world, 0);
}

#[then("Equation Curve3 remains in the browser")]
fn third_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &[THIRD], true);
}

#[then("the prior smaller curve returns")]
fn smaller_curve_returns(world: &mut BddWorld) {
    equation_tool::is_at(world, 1);
}

#[when("the user reopen its equation definition")]
fn edit_third(world: &mut BddWorld) {
    equation_tool::edit(world, THIRD);
}

#[then("its radius expression is 6")]
fn radius_is_6(world: &mut BddWorld) {
    expect::field_value(world, "r(a)", "6");
}

#[then("its angle bounds remain 0 deg to 360 deg")]
fn angles_kept(world: &mut BddWorld) {
    expect::field_value(world, "amin", "0 deg");
    expect::field_value(world, "amax", "360 deg");
}

#[given("polygon dimension d37 is 1 mm")]
fn dimension_is_1(world: &mut BddWorld) {
    // The view of the fixture does not include the polygon.
    pick::look_at_sketch(world);
    annotation::shown(world, &["1"]);
}

#[when(
    "the user create a Parametric Polar curve with radius d37 and angle 90*t over t zero to one"
)]
fn fill_linked_curve(world: &mut BddWorld) {
    equation_tool::fill(world, &LINKED);
}

#[then("the curve is retained at the recorded overlapping radius-1 fixture")]
fn linked_curve_is_added(world: &mut BddWorld) {
    equation_tool::is_added(world);
    start_is_at_radius(world, 0.1);
}

/// The start of the newest curve is `radius` centimeters from the origin.
fn start_is_at_radius(world: &BddWorld, radius: f64) {
    let [[x, y], _] = equation_tool::ends(world);
    assert!(
        (x.hypot(y) - radius).abs() < 1.0e-6, // tol:test
        "curve: expected its start {radius} cm from the origin, got ({x}, {y})"
    );
}

#[when("the user activate Dimension and click the existing d37 annotation")]
fn open_dimension(world: &mut BddWorld) {
    round_tool::press_d(world);
    annotation::click(world, "1");
}

#[then("Edit Dimension d37 shows selected 1 mm")]
fn editor_shows_1(world: &mut BddWorld) {
    round_tool::editor_holds(world, DIMENSION, "1 mm");
}

#[when("the user replace it with 2 and press Enter")]
fn replace_with_2(world: &mut BddWorld) {
    round_tool::type_keys(world, "2");
    common::tap_key_step(world, "Return");
}

#[then("the source polygon enlarges and its annotation displays 2")]
fn dimension_is_2(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["2"]);
    round_tool::has_radius(world, "circle", 2.0);
}

#[when("the user finish and re-enter Sketch1 and edit Equation Curve4")]
fn reenter_and_edit(world: &mut BddWorld) {
    round_tool::leave(world);
    common::click_ui(world, "Finish Sketch");
    expect::text_absent(world, &["Finish Sketch"]);
    world
        .double_click_widget("Sketch1")
        .expect("double-click the row Sketch1");
    expect::text_shown(world, &["Finish Sketch"]);
    equation_tool::edit(world, FOURTH);
}

#[then("its stored radius is d37 and its angle is 90*t")]
fn linked_equations_kept(world: &mut BddWorld) {
    expect::field_value(world, "r(t)", DIMENSION);
    expect::field_value(world, "a(t)", "90*t");
}

#[then("its parameter bounds display 0 ul and 1 ul")]
fn bounds_with_units(world: &mut BddWorld) {
    expect::field_value(world, LOW, "0 ul");
    expect::field_value(world, HIGH, "1 ul");
}

#[when("the user accept the unchanged definition")]
fn accept_unchanged(world: &mut BddWorld) {
    equation_tool::accept(world);
}

#[then("the larger segment shown in that editor is retained")]
fn linked_curve_is_larger(world: &mut BddWorld) {
    start_is_at_radius(world, 0.2);
}

#[given(
    "the user created a fourth Parametric Polar curve with radius d37 and angle 90*t, changed d37 to 2 mm and reopened the fourth curve"
)]
fn linked_curve_in_editor(world: &mut BddWorld) {
    equation_tool::create(world, &LINKED);
    open_dimension(world);
    replace_with_2(world);
    dimension_is_2(world);
    round_tool::leave(world);
    equation_tool::note(world);
    equation_tool::edit(world, FOURTH);
}

#[given("retained Curve4 has minimum zero and maximum one")]
fn range_is_0_to_1(world: &mut BddWorld) {
    let low = expect::number_in_field(world, LOW);
    let high = expect::number_in_field(world, HIGH);
    assert!(
        low == 0.0 && high == 1.0,
        "range: expected 0 to 1, got {low} to {high}"
    );
}

#[when("the user replace the minimum with two")]
fn low_to_two(world: &mut BddWorld) {
    enter_text(world, LOW, "2");
}

#[then("the maximum field is red and acceptance is disabled")]
fn high_is_red(world: &mut BddWorld) {
    expect::red_text(world, HIGH);
    equation_tool::can_accept(world, false);
}

#[when("the user replace the minimum with zero")]
fn low_to_zero(world: &mut BddWorld) {
    enter_text(world, LOW, "0");
}

#[then("the bound error clears and acceptance becomes enabled")]
fn range_is_correct(world: &mut BddWorld) {
    expect::normal_text(world, HIGH);
    equation_tool::can_accept(world, true);
}

#[then("Ready returns with Curve4 retained")]
fn ready_with_fourth(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::browser_rows(world, &[FOURTH], true);
    equation_tool::is_at(world, 0);
}
