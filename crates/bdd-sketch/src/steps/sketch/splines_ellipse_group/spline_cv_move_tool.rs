// SPDX-License-Identifier: GPL-2.0-only
//! Move with the pointer on an interior vertex of a control-vertex spline (#4430).

use super::{super::primitives_group::rect_tool, common, spline_history, spline_move};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

/// The base point from the vertex, and the destination from the base point, in pixels.
const BASE_OFFSET: [i16; 2] = [41, 99];
const DOWN: i16 = 80;
/// The first interior vertex, and the first vertex at the right of the middle.
const VERTEX: usize = 1;
const FIRST_RIGHT: usize = 2;

#[given(
    "the user selects the first interior vertex in Move, chooses a free-canvas base 41 pixels right and 99 pixels down from that vertex, and accepts a destination 80 pixels below the base in the current session"
)]
fn given_coupled_move_done(world: &mut BddWorld) {
    open_move_click_first_interior(world);
    choose_move_point_candidate(world);
    choose_move_base_point(world);
    choose_move_destination(world);
    common::click_ui(world, "Done");
    rect_tool::leave(world);
}

#[given("the coupled Move deformation is retained")]
fn given_coupled_move_retained(world: &mut BddWorld) {
    left_side_moved_down(world);
    deformation_ready(world);
}

#[when("the user opens Move and clicks the first interior vertex")]
fn open_move_click_first_interior(world: &mut BddWorld) {
    spline_move::open(world);
    spline_move::click_point(world, VERTEX);
}

#[when("the user explicitly chooses its Point Sketch1 candidate")]
fn choose_move_point_candidate(world: &mut BddWorld) {
    spline_move::choose_point(world);
}

#[when(
    "the user chooses a free-canvas Base Point 41 screen pixels right and 99 pixels down from that vertex"
)]
fn choose_move_base_point(world: &mut BddWorld) {
    spline_move::choose_base(world, VERTEX, BASE_OFFSET);
}

#[when("the user chooses a destination 80 screen pixels below that base")]
fn choose_move_destination(world: &mut BddWorld) {
    spline_move::choose_destination(world, DOWN);
}

#[then("the interior vertex and the left endpoint visibly move down")]
fn left_side_moved_down(world: &mut BddWorld) {
    spline_move::went_down(world, &[0, VERTEX]);
}

#[then("the spline changes shape while the right-side points remain at their initial locations")]
fn right_side_stays(world: &mut BddWorld) {
    let [before, after] = spline_move::before_and_after(world);
    assert_eq!(after[FIRST_RIGHT..], before[FIRST_RIGHT..], "right side");
}

#[then("the deformation remains and Ready returns")]
fn deformation_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    spline_history::is_at(world, 0);
}

#[then("the initial control polygon and curve return")]
fn initial_polygon_and_curve_return(world: &mut BddWorld) {
    spline_history::is_at(world, 1);
}

#[then("the coupled deformation returns")]
fn coupled_deformation_returns(world: &mut BddWorld) {
    spline_history::is_at(world, 0);
}
