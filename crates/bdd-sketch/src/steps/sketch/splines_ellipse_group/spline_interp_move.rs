// SPDX-License-Identifier: GPL-2.0-only
//! Move with the pointer on the middle fit point of an interpolation spline (#4430).

use super::{
    super::{pick, primitives_group::rect_tool},
    common, spline_history, spline_move,
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

/// The middle one of the three fit points, and the two others.
const MIDDLE: usize = 1;
const ENDS: [usize; 2] = [0, 2];
/// The base point from the middle fit point, and the destination from the base point, in pixels.
const BASE_OFFSET: [i16; 2] = [251, 240];
const DOWN: i16 = 60;

#[given("the user opens Move with Copy, Precise Input and Optimize for Single Selection unchecked")]
fn open_move_unchecked(world: &mut BddWorld) {
    spline_move::open(world);
    for option in ["Copy", "Precise Input", "Optimize for Single Selection"] {
        if world.find_widget(option).is_ok_and(|node| node.checked) {
            common::click_ui(world, option);
        }
        expect::widget_checked(world, &[option], false);
    }
}

#[when(
    "the user clicks the middle fit point, clicks in its candidate area, chooses Base Point and clicks a canvas base"
)]
fn move_retry_without_changing(world: &mut BddWorld) {
    spline_move::click_point(world, MIDDLE);
    pick::chooser_open(world);
    pick::click_chooser_area(world);
    spline_move::choose_base(world, MIDDLE, BASE_OFFSET);
}

#[then("Move returns to geometry selection without changing the curve")]
fn move_at_geometry_selection(world: &mut BddWorld) {
    expect::status(world, &["Select sketch geometry to move"]);
    spline_history::is_at(world, 0);
}

#[when("the user clicks the middle fit point again and selects its Point candidate row")]
fn move_select_middle_fit_point(world: &mut BddWorld) {
    spline_move::click_point(world, MIDDLE);
    spline_move::choose_point(world);
}

#[when(
    "the user chooses Base Point 251 screen pixels right and 240 pixels down from the original middle fit point"
)]
fn move_choose_base_point(world: &mut BddWorld) {
    spline_move::choose_base(world, MIDDLE, BASE_OFFSET);
}

#[then("the status requests the Move end point")]
fn status_requests_move_end(world: &mut BddWorld) {
    expect::status(world, &["Select endpoint for Move"]);
}

#[when("the user chooses a destination 60 screen pixels below that base")]
fn move_destination_60_below(world: &mut BddWorld) {
    spline_move::choose_destination(world, DOWN);
}

#[then("the middle fit point visibly moves down and the curve deepens")]
fn middle_fit_moved_down(world: &mut BddWorld) {
    spline_move::went_down(world, &[MIDDLE]);
}

#[then("both endpoints remain at their earlier locations")]
fn endpoints_unchanged(world: &mut BddWorld) {
    let [before, after] = spline_move::before_and_after(world);
    assert_eq!(ENDS.map(|end| after[end]), ENDS.map(|end| before[end]));
}

#[then("Ready returns with the deeper curve retained and 142 dimensions needed")]
fn ready_deeper_curve_142(world: &mut BddWorld) {
    deeper_curve_retained(world);
    expect::dimensions_needed(world, 142);
}

#[given(
    "the user selects the middle fit point in Move, sets a free-canvas base 251 pixels right and 240 pixels down from the fit point, and accepts a target 60 pixels below that base in the current session"
)]
fn move_middle_fit_point_in_session(world: &mut BddWorld) {
    spline_move::open(world);
    move_select_middle_fit_point(world);
    move_choose_base_point(world);
    move_destination_60_below(world);
    common::click_ui(world, "Done");
    rect_tool::leave(world);
}

#[given("the deeper interpolation curve is retained after Move")]
fn deeper_curve_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    middle_fit_moved_down(world);
    spline_history::is_at(world, 0);
}

#[then("the shallower curve and its earlier middle-point position return")]
fn shallower_curve_returns(world: &mut BddWorld) {
    spline_history::is_at(world, 1);
}

#[then("the deeper curve and its moved middle-point position return")]
fn deeper_curve_returns(world: &mut BddWorld) {
    spline_history::is_at(world, 0);
}
