// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Three Point Center Rectangle, part 1: real clicks, real keys, and real checks (#4430).

use super::{rect_measure, rect_shape, rect_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then, when};

#[given(
    "a writable copy of `fixtures/cad/rectangle-three-point-center/measured-oriented.opd` is open with Sketch1 being edited"
)]
fn a_writable_copy_of_fixture_is_open(world: &mut BddWorld, step: &Step) {
    rect_tool::open_step_fixture(world, step);
}

#[given(
    "a writable copy of `fixtures/cad/rectangle-three-point-center/yz-28-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given(
    "a writable copy of `fixtures/cad/rectangle-three-point-center/editable-linked-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given(
    "`fixtures/cad/rectangle-three-point-center/resized-midpoint-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn a_writable_copy_of_fixture_is_open_2(world: &mut BddWorld, step: &Step) {
    rect_tool::open_step_fixture(world, step);
}

#[when(
    "the user choose Three Point Center Rectangle and select its center, an oblique orientation point and a width point"
)]
#[when(
    "the user invoke Three Point Center Rectangle and select a center, oblique second point and nonzero-width third point"
)]
fn choose_three_point_center_rectangle_and_select(world: &mut BddWorld) {
    rect_tool::draw(world, rect_tool::THREE_POINT_CENTER);
}

#[then("an oblique rectangle with center construction geometry is committed")]
#[then("the oblique rectangle and center construction geometry are committed")]
fn an_oblique_rectangle_with_center_construction_geometry(world: &mut BddWorld) {
    rect_shape::is_oblique(world);
    rect_shape::is_centered_on_first(world);
}

#[then("the rectangle and construction geometry remain")]
#[then("the rectangle and construction geometry return")]
#[then("a rectangle with center construction geometry remains")]
fn rectangle_and_construction_geometry_remain(world: &mut BddWorld) {
    rect_shape::has_diagonals(world);
}

#[given("the user starts Three Point Center Rectangle and selects its center")]
#[when("the user start Three Point Center Rectangle and select the center")]
fn starts_three_point_center_rectangle_and_selects(world: &mut BddWorld) {
    rect_tool::start_at_first(world, rect_tool::THREE_POINT_CENTER);
}

#[given("the command requests its second point")]
fn command_requests_its_second_point(world: &mut BddWorld) {
    rect_tool::asks_for_second(world, rect_tool::THREE_POINT_CENTER);
}

#[when("the user enter 0 and press Return")]
fn enter_0_and_press_return(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
}

#[then("the zero expression remains red and Select second point remains active")]
fn zero_expression_remains_red_and_select_second(world: &mut BddWorld) {
    rect_tool::zero_is_red(world, "Length", "Select second point");
}

#[then("no modal warning or completed new rectangle appears")]
#[then("no completed rectangle or modal warning appears")]
fn no_modal_warning_or_completed_new_rectangle(world: &mut BddWorld) {
    rect_shape::no_warning_and_nothing_new(world);
}

#[then("the numeric entry clears while Select second point remains active")]
fn numeric_entry_clears_while_select_second_point(world: &mut BddWorld) {
    rect_tool::asks_for_second(world, rect_tool::THREE_POINT_CENTER);
    rect_tool::typed_size_is_gone(world, "Length");
}

#[then("Ready returns without a completed rectangle")]
#[then("Ready returns without retained rectangle or construction geometry")]
#[then("no partial rectangle remains and Ready returns")]
fn ready_returns_without_a_completed_rectangle(world: &mut BddWorld) {
    rect_shape::ready_and_nothing_new(world);
}

#[then("the prompt changes to Select second point with length and angle fields")]
fn prompt_changes_to_select_second_point_with(world: &mut BddWorld) {
    expect::status(world, &["Select second point"]);
    expect::text_shown(world, &["Length", "Angle"]);
}

#[when("the user select a distinct second point")]
fn select_a_distinct_second_point(world: &mut BddWorld) {
    rect_tool::click_second(world);
}

#[then("the prompt changes to Select third point with a distance field")]
fn prompt_changes_to_select_third_point_with(world: &mut BddWorld) {
    rect_tool::asks_for_width(world, rect_tool::THREE_POINT_CENTER);
}

#[then("the new rectangle and its construction geometry disappear")]
fn new_rectangle_and_its_construction_geometry_disappear(world: &mut BddWorld) {
    rect_shape::nothing_new(world);
}

#[given(
    "the user creates a Three Point Center Rectangle using first-axis size 12.754 mm, direction 30 degrees and width 5.187 mm"
)]
fn creates_a_three_point_center_rectangle_using(world: &mut BddWorld) {
    rect_tool::draw_typed(
        world,
        rect_tool::THREE_POINT_CENTER,
        &["12.754", "30", "5.187"],
    );
}

#[given("the user exits the command, then undoes and redoes the creation")]
fn exits_command_then_undoes_and_redoes_creation(world: &mut BddWorld) {
    rect_tool::leave(world);
    rect_tool::undo_and_redo(world);
}

#[when("the user open Measure and select the adjacent sides as Curves")]
#[when("the user opens Measure and selects adjacent sides as Curves")]
#[when("the user open Measure and select the two adjacent Curve edges")]
#[when("the user opens Measure and selects adjacent rectangle edges")]
fn open_measure_and_select_adjacent_sides_as(world: &mut BddWorld) {
    rect_measure::measure_top_corner(world);
}

#[when("the user measure the adjacent Curve sides")]
#[when("the user measures the adjacent Curve sides")]
fn measure_adjacent_curve_sides(world: &mut BddWorld) {
    rect_measure::measure_top_corner(world);
}

#[then("their lengths are 12.754 mm and 5.187 mm for this fixture")]
#[then("their lengths are 12.754 mm and 5.187 mm")]
fn their_lengths_are_12_754_mm_and(world: &mut BddWorld) {
    rect_measure::lengths_measured(world, ["12.754", "5.187"]);
}

#[then("the angle is 90.00 degrees with minimum distance 0.000 mm")]
fn angle_is_90_00_degrees_with_minimum(world: &mut BddWorld) {
    rect_measure::right_and_touching(world);
}

#[when(
    "the user chooses Three Point Center Rectangle and clicks the recorded center at (600, 850)"
)]
#[when("the user clicks the recorded center at (650, 420) in the captured window layout")]
#[when("the user clicks the marker at (652, 410)")]
#[when("the user clicks (710, 480) and presses Escape")]
fn chooses_three_point_center_rectangle_and_clicks(_world: &mut BddWorld, step: &Step) {
    expect::not_implemented(&step.value);
}

#[when("the pointer remains at that location during the following keyboard inputs")]
fn pointer_remains_at_that_location_during_following(_world: &mut BddWorld, step: &Step) {
    expect::not_implemented(&step.value);
}

#[then("the first size field is locked at 6.000 mm")]
fn first_size_field_is_locked_at_6(world: &mut BddWorld) {
    rect_tool::locked_then(world, ("Length", "6"), "Angle");
}
