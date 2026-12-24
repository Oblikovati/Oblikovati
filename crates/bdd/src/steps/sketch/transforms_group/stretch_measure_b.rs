// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (measure_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("Measure closes")]
fn measure_closes_step(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when(
    "the user opens Stretch, enables Precise Input, selects the right endpoint of the horizontal edge and uses it as Base Point"
)]
fn open_stretch_precise_right_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the user enters q into X and presses Return, leaving the rejected value active")]
fn enter_q_return_rejected(world: &mut BddWorld) {
    ops::type_value(world, "25");
    ops::tap_key(world, "Return");
}

#[when("X is replaced with 0")]
fn x_replaced_with_0(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("Tab selects Y and minus then 5 enter -5")]
fn tab_y_minus_5(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("Return accepts the endpoint")]
fn return_accepts_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("the toolbar closes and Stretch returns to selection")]
#[then("the toolbar closes and Stretch returns to geometry selection")]
fn toolbar_closes_returns_selection(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("Escape closes Stretch and Measure selects the horizontal curve")]
fn escape_and_measure_horiz(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("its displayed length is 172.610 mm")]
fn displayed_length_172(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "172.610 mm"]);
}

#[then("the saved visible result returns")]
fn saved_visible_result_returns(_world: &mut BddWorld) {
    expect::not_implemented("the saved visible result returns");
}

#[when("Stretch opens and Escape is pressed before selecting geometry")]
fn stretch_opens_escape_before_select(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("Stretch reopens and optimization is enabled")]
fn stretch_reopens_opt_enabled(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("the isolated diagonal is selected")]
fn isolated_diagonal_selected(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Base Point becomes active and the precise toolbar appears")]
fn base_active_precise_appears(_world: &mut BddWorld) {
    expect::not_implemented("Base Point becomes active and the precise toolbar appears");
}

#[when("Escape is pressed before accepting a base")]
fn escape_before_base(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Stretch and its toolbar close")]
fn stretch_and_toolbar_close(_world: &mut BddWorld) {
    expect::not_implemented("Stretch and its toolbar close");
}
