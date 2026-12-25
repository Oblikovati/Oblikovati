// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Three Point Rectangle, part 1: real clicks, real keys, and real checks (#4430).

use super::{super::measure_tool, common, rect_measure, rect_shape, rect_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then, when};

#[given(
    "`fixtures/cad/rectangle-three-point/measured-oblique.opd` is open with Sketch1 being edited"
)]
#[given(
    "a writable copy of `fixtures/cad/rectangle-three-point/editable-measured-angle-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn a_writable_copy_of_fixture_is_open(world: &mut BddWorld, step: &Step) {
    rect_tool::open_step_fixture(world, step);
}

#[when(
    "the user select Three Point Rectangle, choose two corners defining an oblique first edge, then choose its width"
)]
fn select_three_point_rectangle_choose_two_corners(world: &mut BddWorld) {
    rect_tool::draw(world, rect_tool::THREE_POINT);
}

#[then("four connected sides form a rectangle with the chosen first-edge direction")]
fn four_connected_sides_form_a_rectangle_with(world: &mut BddWorld) {
    rect_shape::has_picked_direction(world);
}

#[when("the user start Three Point Rectangle and select the first corner")]
#[given("the user starts Three Point Rectangle and selects a first corner at a chosen location")]
#[when("the user choose Three Point Rectangle and select the fixture first corner")]
fn start_three_point_rectangle_and_select_first(world: &mut BddWorld) {
    rect_tool::start_at_first(world, rect_tool::THREE_POINT);
}

#[then("the prompt is Select second corner")]
fn prompt_is_select_second_corner(world: &mut BddWorld) {
    rect_tool::asks_for_second(world, rect_tool::THREE_POINT);
}

#[then("Ready returns with no new rectangle")]
#[then("Ready returns without retained edges from the partial rectangle")]
fn ready_returns_with_no_new_rectangle(world: &mut BddWorld) {
    rect_shape::ready_and_nothing_new(world);
}

#[when("the user select distinct first and second corners through Three Point Rectangle")]
fn select_distinct_first_and_second_corners_through(world: &mut BddWorld) {
    rect_tool::start_at_first(world, rect_tool::THREE_POINT);
    rect_tool::click_second(world);
}

#[then("the prompt is Select third corner")]
fn prompt_is_select_third_corner(world: &mut BddWorld) {
    expect::status(world, &["Select third corner"]);
}

#[when("the user click the same location again")]
fn click_same_location_again(world: &mut BddWorld) {
    rect_tool::click_first(world);
}

#[then("the command remains at Select second corner with zero length and no modal error")]
fn command_remains_at_select_second_corner_with(world: &mut BddWorld) {
    rect_tool::asks_for_second(world, rect_tool::THREE_POINT);
    expect::field_value(world, "Length", "0.000 mm");
    rect_shape::no_warning_and_nothing_new(world);
}

#[when(
    "the user select a distinct second corner defining an oblique first edge and a third point with nonzero width"
)]
fn select_a_distinct_second_corner_defining_an(world: &mut BddWorld) {
    rect_tool::click_second(world);
    rect_tool::click_third(world);
}

#[then("the oblique rectangle is committed and the prompt returns to Select first corner")]
fn oblique_rectangle_is_committed_and_prompt_returns(world: &mut BddWorld) {
    rect_shape::is_oblique(world);
    rect_tool::asks_for_first(world);
}

#[when("the user press Escape and Ctrl+Z")]
fn press_escape_and_ctrl_z(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::undo_step(world);
}

#[then("the rectangle disappears")]
fn rectangle_disappears(world: &mut BddWorld) {
    rect_shape::nothing_new(world);
}

#[then("the rectangle returns")]
fn rectangle_returns(world: &mut BddWorld) {
    rect_shape::is_oblique(world);
}

#[given("the reconstructed oblique rectangle is visible")]
fn reconstructed_oblique_rectangle_is_visible(world: &mut BddWorld) {
    rect_shape::has_four_sides(world);
}

#[when("the user open Measure and select the two adjacent edges away from midpoint snaps")]
#[when("the user open Measure and select the two adjacent edges")]
fn open_measure_and_select_two_adjacent_edges(world: &mut BddWorld) {
    rect_measure::measure_sides(world, [0, 1]);
}

#[when("the user opens Measure and selects adjacent length and width edges")]
fn opens_measure_and_selects_adjacent_length_and(world: &mut BddWorld) {
    rect_measure::measure_sides(world, [0, 1]);
}

#[then("both selections are Curves")]
fn both_selections_are_curves(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve", "Selection 2: Curve"]);
}

#[then("their lengths are 10.912 mm and 5.296 mm for this fixture")]
fn their_lengths_are_10_912_mm_and(world: &mut BddWorld) {
    rect_measure::lengths_measured(world, ["10.912", "5.296"]);
}

#[then("the angle is 90.00 degrees and minimum distance is 0.000 mm")]
#[then("their angle is 90.00 degrees and minimum distance is 0.000 mm")]
fn angle_is_90_00_degrees_and_minimum(world: &mut BddWorld) {
    rect_measure::right_and_touching(world);
}

#[when("the user enter 6 and press Tab")]
fn enter_6_and_press_tab(world: &mut BddWorld) {
    rect_tool::keys(world, &["6", "Tab"]);
}

#[then("the first-edge length is locked at 6.000 mm and the angle field is focused")]
fn first_edge_length_is_locked_at_6(world: &mut BddWorld) {
    rect_tool::locked_then(world, ("Length", "6"), "Angle");
}

#[when("the user press 3 and then 0 for the angle")]
fn press_3_and_then_0_for_angle(world: &mut BddWorld) {
    rect_tool::keys(world, &["3", "0"]);
}

#[then("the command requests Select third corner with a distance field")]
fn command_requests_select_third_corner_with_a(world: &mut BddWorld) {
    rect_tool::asks_for_width(world, rect_tool::THREE_POINT);
}

#[given(
    "the user starts Three Point Rectangle, selects a first corner and enters length 6 mm and angle 30 degrees"
)]
fn starts_three_point_rectangle_selects_a_first(world: &mut BddWorld) {
    rect_tool::start_at_first(world, rect_tool::THREE_POINT);
    rect_tool::keys(world, &["6", "Tab", "30", "Return"]);
}

#[given("the numeric first edge has been accepted")]
fn numeric_first_edge_has_been_accepted(world: &mut BddWorld) {
    rect_tool::asks_for_width(world, rect_tool::THREE_POINT);
}

#[when("the user enter 0 in the third-corner distance field and press Return")]
fn enter_0_in_third_corner_distance_field(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
}
