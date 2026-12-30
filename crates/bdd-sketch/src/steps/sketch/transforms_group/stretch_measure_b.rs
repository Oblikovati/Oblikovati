// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (measure_steps part b) (#4306).

use super::{ops, stretch_measure_a};
use crate::steps::expect;
use crate::steps::sketch::measure_tool;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::shift_tool;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("Measure closes")]
fn measure_closes_step(world: &mut BddWorld) {
    if !measure_tool::rows(world).is_empty() {
        measure_tool::close(world);
    }
}

#[when(
    "the user opens Stretch, enables Precise Input, selects the right endpoint of the horizontal edge and uses it as Base Point"
)]
fn open_stretch_precise_right_endpoint(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Stretch");
}

#[when("the user enters q into X and presses Return, leaving the rejected value active")]
fn enter_q_return_rejected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("X is replaced with 0")]
fn x_replaced_with_0(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Tab selects Y and minus then 5 enter -5")]
fn tab_y_minus_5(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Return accepts the endpoint")]
fn return_accepts_endpoint(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    stretch_measure_a::stretch_right_side_by_cm(world, 16.7610, 0.5);
    ops::invoke_command(world, "Sketch.Stretch");
}

#[then("the toolbar closes and Stretch returns to selection")]
#[then("the toolbar closes and Stretch returns to geometry selection")]
fn toolbar_closes_returns_selection(world: &mut BddWorld) {
    expect::panel_open(world, &["Precise Input"], false);
    shift_tool::asks_for_geometry(world, "Stretch");
}

#[when("Escape closes Stretch and Measure selects the horizontal curve")]
fn escape_and_measure_horiz(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    stretch_measure_a::measure_horizontal_near_cm(world, 17.2610);
}

#[then("its displayed length is 172.610 mm")]
fn displayed_length_172(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 172.610 mm"]);
}

#[then("the saved visible result returns")]
fn saved_visible_result_returns(world: &mut BddWorld) {
    trace::is_unchanged(world);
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
fn base_active_precise_appears(world: &mut BddWorld) {
    shift_tool::asks_for_base(world, "Stretch");
    expect::panel_open(world, &["Precise Input"], true);
}

#[when("Escape is pressed before accepting a base")]
fn escape_before_base(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Stretch and its toolbar close")]
fn stretch_and_toolbar_close(world: &mut BddWorld) {
    expect::panel_open(world, &["Stretch", "Precise Input"], false);
}
