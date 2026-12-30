// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (measure_steps part b) (#4306).

use super::{
    ops, rotate_picks, rotate_state, shift_precise, shift_tool, stretch_measure_a,
    stretch_tool::{self, STRETCH},
};
use crate::steps::{expect, sketch::measure_tool};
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
    stretch_tool::open(world, true, true);
    stretch_tool::pick_lower_right_corner(world);
    stretch_tool::is_at_end_point(world);
}

#[when("the user enters q into X and presses Return, leaving the rejected value active")]
fn enter_q_return_rejected(world: &mut BddWorld) {
    shift_precise::replace(world, "X", "q");
    ops::tap_key(world, "Return");
    stretch_tool::is_at_end_point(world);
    expect::field_value(world, "X", "q");
}

#[when("X is replaced with 0")]
fn x_replaced_with_0(world: &mut BddWorld) {
    shift_precise::replace(world, "X", "0");
}

#[when("Tab selects Y and minus then 5 enter -5")]
fn tab_y_minus_5(world: &mut BddWorld) {
    stretch_tool::tab_to(world, "Y", "-5");
    shift_tool::typed(world, [0.0, -0.5]);
}

#[when("Return accepts the endpoint")]
fn return_accepts_endpoint(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the toolbar closes and Stretch returns to selection")]
#[then("the toolbar closes and Stretch returns to geometry selection")]
fn toolbar_closes_returns_selection(world: &mut BddWorld) {
    expect::panel_open(world, &["Precise Input"], false);
    shift_tool::asks_for_geometry(world, "Stretch");
}

#[when("Escape closes Stretch and Measure selects the horizontal curve")]
fn escape_and_measure_horiz(world: &mut BddWorld) {
    stretch_tool::moved_with_joints(world);
    ops::tap_key(world, "Escape");
    stretch_tool::is_closed(world);
    stretch_measure_a::measure_horizontal_near_cm(world, 17.2610);
}

#[then("its displayed length is 172.610 mm")]
fn displayed_length_172(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 172.610 mm"]);
}

#[then("the saved visible result returns")]
fn saved_visible_result_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[when("Stretch opens and Escape is pressed before selecting geometry")]
fn stretch_opens_escape_before_select(world: &mut BddWorld) {
    shift_tool::open(world, STRETCH);
    ops::tap_key(world, "Escape");
}

#[when("Stretch reopens and optimization is enabled")]
fn stretch_reopens_opt_enabled(world: &mut BddWorld) {
    stretch_tool::open(world, true, true);
}

#[when("the isolated diagonal is selected")]
fn isolated_diagonal_selected(world: &mut BddWorld) {
    rotate_picks::only_diagonal(world);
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
    stretch_tool::is_closed(world);
}
