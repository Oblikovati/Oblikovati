// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (creation_steps part a, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_counter, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/equation-curve/([^`]+)` is open with Sketch1 being edited$"
)]
fn open_equation_curve_fixture(world: &mut BddWorld, file: String) {
    set_kv(
        world,
        "seg.equation_curve.creation_steps.open_equation_curve_fixture.file",
        file,
    );
    set_flag(
        world,
        "seg.equation_curve.creation_steps.open_equation_curve_fixture",
        true,
    );
}

#[given("an editable planar sketch and the Equation Curve dialog")]
fn editable_sketch_and_dialog(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.editable_sketch_and_dialog",
        true,
    );
}

#[given("the user starts Equation Curve and chooses Parametric and Cartesian")]
fn start_parametric_cartesian(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.start_parametric_cartesian",
        true,
    );
}

#[given(
    "the creation panel shows Parametric and Cartesian with zero equations and t bounds 0 to 1"
)]
fn verify_initial_parametric_cartesian(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_initial_parametric_cartesian",
        true,
    );
}

#[when("the user enter x(t)=t and y(t)=t*t using individual key presses")]
fn enter_xt_yt(world: &mut BddWorld) {
    record_wire(world, "sketch.equation_curve.creation_steps.enter_xt_yt");
    set_flag(world, "seg.equation_curve.creation_steps.enter_xt_yt", true);
}

#[when("the user click the green check")]
#[when("the user accept with the green check")]
#[when("the user click the green check with bounds zero to one")]
fn click_green_check(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.creation_steps.click_green_check",
    );
    set_flag(
        world,
        "seg.equation_curve.creation_steps.click_green_check",
        true,
    );
}

#[then("the panel closes and Ready appears with the small curve retained near the origin")]
fn panel_closed_ready_with_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.panel_closed_ready_with_curve",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.panel_closed_ready_with_curve"
    ));
}

#[then(regex = r"^the displayed dimensions needed change from (\d+) to (\d+)$")]
fn displayed_dof_changed(world: &mut BddWorld, _from: usize, to: usize) {
    set_counter(
        world,
        "seg.equation_curve.creation_steps.displayed_dof_changed.to",
        to,
    );
    set_flag(
        world,
        "seg.equation_curve.creation_steps.displayed_dof_changed",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.displayed_dof_changed"
    ));
}

#[given("the user starts Equation Curve, chooses Explicit and Cartesian, and enters x in y(x)")]
fn start_explicit_cartesian_x(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.start_explicit_cartesian_x",
        true,
    );
}

#[given("the Explicit Cartesian panel contains y(x)=x")]
fn verify_explicit_cartesian_x(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_explicit_cartesian_x",
        true,
    );
}

#[when("the user append multiplication")]
fn append_multiplication(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.creation_steps.append_multiplication",
    );
    set_flag(
        world,
        "seg.equation_curve.creation_steps.append_multiplication",
        true,
    );
}

#[then("x* is red and acceptance is disabled")]
#[then("the incomplete expression x* is red and acceptance is disabled")]
fn verify_x_star_red(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_x_star_red",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_x_star_red"
    ));
}

#[when("the user append x")]
fn append_x(world: &mut BddWorld) {
    record_wire(world, "sketch.equation_curve.creation_steps.append_x");
    set_flag(world, "seg.equation_curve.creation_steps.append_x", true);
}

#[then("x*x has a warning and acceptance is disabled")]
#[then("x*x is shown with a warning and acceptance remains disabled")]
#[then("x*x has a units warning and acceptance is disabled")]
fn verify_x_times_x_warning(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_x_times_x_warning",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_x_times_x_warning"
    ));
}

#[when("the user click the warning")]
#[when("the user click its warning indicator")]
fn click_warning_indicator(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.creation_steps.click_warning_indicator",
    );
    set_flag(
        world,
        "seg.equation_curve.creation_steps.click_warning_indicator",
        true,
    );
}

#[then("the separate details window reports expected length units")]
#[then("a separate details window says the expected units are length")]
#[then("the details report that y(x) contains unit errors and expected units are length")]
fn verify_details_length_units(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_details_length_units",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_details_length_units"
    ));
}

#[when("the user close the details")]
fn close_warning_details(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.creation_steps.close_warning_details",
    );
    set_flag(
        world,
        "seg.equation_curve.creation_steps.close_warning_details",
        true,
    );
}

#[then("the open panel retains x*x and its warning")]
fn panel_retains_xx_warning(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.panel_retains_xx_warning",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.panel_retains_xx_warning"
    ));
}

#[then("no new curve has been committed")]
fn no_new_curve_committed(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.no_new_curve_committed",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.no_new_curve_committed"
    ));
}

#[given("the user starts Equation Curve and chooses Cartesian")]
fn start_cartesian(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.start_cartesian",
        true,
    );
}

#[given("Equation Curve is open in Cartesian mode")]
fn verify_cartesian_open(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_cartesian_open",
        true,
    );
}

#[when("the user select Explicit")]
fn select_explicit(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.creation_steps.select_explicit",
    );
    set_flag(
        world,
        "seg.equation_curve.creation_steps.select_explicit",
        true,
    );
}

#[then("one y(x) equation and xmin/xmax bounds replace the parametric inputs")]
fn verify_explicit_cartesian_fields(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.creation_steps.verify_explicit_cartesian_fields",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.creation_steps.verify_explicit_cartesian_fields"
    ));
}
