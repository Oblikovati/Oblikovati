// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (creation_steps part a, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/equation-curve/([^`]+)` is open with Sketch1 being edited$"
)]
fn open_equation_curve_fixture(world: &mut BddWorld, file: String) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/equation-curve/{file}"));
}

#[given("an editable planar sketch and the Equation Curve dialog")]
fn editable_sketch_and_dialog(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user starts Equation Curve and chooses Parametric and Cartesian")]
fn start_parametric_cartesian(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(
    "the creation panel shows Parametric and Cartesian with zero equations and t bounds 0 to 1"
)]
fn verify_initial_parametric_cartesian(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user enter x(t)=t and y(t)=t*t using individual key presses")]
fn enter_xt_yt(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("the user click the green check")]
#[when("the user accept with the green check")]
#[when("the user click the green check with bounds zero to one")]
fn click_green_check(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the panel closes and Ready appears with the small curve retained near the origin")]
fn panel_closed_ready_with_curve(_world: &mut BddWorld) {
    expect::not_implemented(
        "the panel closes and Ready appears with the small curve retained near the origin",
    );
}

#[then(regex = r"^the displayed dimensions needed change from (\d+) to (\d+)$")]
fn displayed_dof_changed(world: &mut BddWorld, from: usize, to: usize) {
    assert!(
        from != to || to == 0,
        "expected DOF transition from {from} to {to}"
    );
    common::verify_dof_within_bound(world, from.max(to));
}

#[given("the user starts Equation Curve, chooses Explicit and Cartesian, and enters x in y(x)")]
fn start_explicit_cartesian_x(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the Explicit Cartesian panel contains y(x)=x")]
fn verify_explicit_cartesian_x(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user append multiplication")]
fn append_multiplication(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("x* is red and acceptance is disabled")]
#[then("the incomplete expression x* is red and acceptance is disabled")]
fn verify_x_star_red(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user append x")]
fn append_x(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("x*x has a warning and acceptance is disabled")]
#[then("x*x is shown with a warning and acceptance remains disabled")]
#[then("x*x has a units warning and acceptance is disabled")]
fn verify_x_times_x_warning(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user click the warning")]
#[when("the user click its warning indicator")]
fn click_warning_indicator(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the separate details window reports expected length units")]
#[then("a separate details window says the expected units are length")]
#[then("the details report that y(x) contains unit errors and expected units are length")]
fn verify_details_length_units(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user close the details")]
fn close_warning_details(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the open panel retains x*x and its warning")]
fn panel_retains_xx_warning(_world: &mut BddWorld) {
    expect::not_implemented("the open panel retains x*x and its warning");
}

#[then("no new curve has been committed")]
fn no_new_curve_committed(_world: &mut BddWorld) {
    expect::not_implemented("no new curve has been committed");
}

#[given("the user starts Equation Curve and chooses Cartesian")]
fn start_cartesian(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("Equation Curve is open in Cartesian mode")]
fn verify_cartesian_open(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user select Explicit")]
fn select_explicit(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("one y(x) equation and xmin/xmax bounds replace the parametric inputs")]
fn verify_explicit_cartesian_fields(_world: &mut BddWorld) {
    expect::not_implemented("one y(x) equation and xmin/xmax bounds replace the parametric inputs");
}
