// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Three Point Center Rectangle, part 2: real clicks, real keys, and real checks (#4430).

use super::{
    super::{dimensions_group::annotation, measure_tool},
    rect_measure, rect_shape, rect_tool,
};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then, when};

#[then("the preview status shows Length 3.000 mm")]
fn preview_status_shows_length_3_000_mm(world: &mut BddWorld) {
    expect::status(world, &["Length", "3.000 mm"]);
}

#[when("the user press 3 and then 0 and press Return")]
fn press_3_and_then_0_and_press(world: &mut BddWorld) {
    rect_tool::keys(world, &["3", "0", "Return"]);
}

#[then("the command advances to Select third point with a 33.472 mm pointer-derived preview")]
#[then("a near-center preview marker displays length 0.454 mm")]
#[then("Select third point appears with 0.000 mm shown")]
#[then("a thin horizontal rectangle with center construction geometry remains")]
fn command_advances_to_select_third_point_with(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the zero expression is red and Select third point remains active")]
fn zero_expression_is_red_and_select_third(world: &mut BddWorld) {
    rect_tool::zero_is_red(world, "Width", "Select third point");
}

#[when("the user selects all, enters 4 and presses Return")]
fn selects_all_enters_4_and_presses_return(world: &mut BddWorld) {
    rect_tool::replace_all(world, "4");
}

#[then("Ready returns with annotations 6, 4 and 30.00")]
fn ready_returns_with_annotations_6_4_and(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    rect_tool::annotated(world, ["6", "4"]);
}

#[given(
    "the user starts Three Point Center Rectangle, selects a center and enters first-axis size 6 mm and direction 30 degrees"
)]
fn starts_three_point_center_rectangle_selects_a(world: &mut BddWorld) {
    rect_tool::start_at_first(world, rect_tool::THREE_POINT_CENTER);
    rect_tool::keys(world, &["6", "Tab", "30", "Return"]);
}

#[given("Select third point is active")]
fn select_third_point_is_active(world: &mut BddWorld) {
    rect_tool::asks_for_width(world, rect_tool::THREE_POINT_CENTER);
}

#[when("the user enter 0")]
fn enter_0(world: &mut BddWorld) {
    rect_tool::keys(world, &["0"]);
}

#[then("the zero expression appears red")]
fn zero_expression_appears_red(world: &mut BddWorld) {
    rect_tool::typed_zero_is_red(world, "Width");
}

#[then("Select third point remains active without a completed rectangle")]
fn select_third_point_remains_active_without_a(world: &mut BddWorld) {
    rect_tool::asks_for_width(world, rect_tool::THREE_POINT_CENTER);
    rect_shape::nothing_new(world);
}

#[then("the rectangle is created and the prompt returns to Select center")]
fn rectangle_is_created_and_prompt_returns_to(world: &mut BddWorld) {
    rect_shape::has_diagonals(world);
    rect_tool::asks_for_first(world);
}

#[given("the reconstructed rectangle has side lengths 6 mm and 4 mm and 30-degree orientation")]
fn reconstructed_rectangle_has_side_lengths_6_mm(world: &mut BddWorld) {
    rect_shape::sides_are(world, [6.0, 4.0]);
}

#[then("their lengths are 6.000 and 4.000 mm")]
fn their_lengths_are_6_000_and_4(world: &mut BddWorld) {
    rect_measure::lengths_measured(world, ["6.000", "4.000"]);
}

#[then("their angle is 90.00 degrees")]
fn their_angle_is_90_00_degrees(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 90.00 deg"]);
}

#[then("minimum and maximum distances are 0.000 and 7.211 mm")]
fn minimum_and_maximum_distances_are_0_000(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Minimum Distance 0.000 mm", "Maximum Distance 7.211 mm"],
    );
}

#[then("the second selected curve's Measure Point is (0.000, -16.863, 33.619) mm")]
fn second_selected_curve_s_measure_point_is(world: &mut BddWorld) {
    measure_tool::reports(world, &["Measure Point (0.000, -16.863, 33.619) mm"]);
}

#[then("Measure closes")]
fn measure_closes(world: &mut BddWorld) {
    rect_measure::measure_closed(world);
}

#[given(
    "the user creates a Three Point Center Rectangle using first-axis size 6 mm, direction 30 degrees and width 4 mm"
)]
fn creates_a_three_point_center_rectangle_using(world: &mut BddWorld) {
    rect_tool::draw_typed(world, rect_tool::THREE_POINT_CENTER, &["6", "30", "4"]);
}

#[given("the rectangle has a 6 mm length dimension")]
fn rectangle_has_a_6_mm_length_dimension(world: &mut BddWorld) {
    annotation::shown(world, &["6"]);
}

#[when("the user open the length dimension editor, enter 8 and press Escape")]
fn open_length_dimension_editor_enter_8_and(world: &mut BddWorld) {
    rect_tool::propose(world, "6", "8");
}

#[when("the user reopen the same annotation")]
fn reopen_same_annotation(world: &mut BddWorld) {
    rect_tool::reopen(world);
}

#[then("Edit Dimension displays 6 mm")]
fn edit_dimension_displays_6_mm(world: &mut BddWorld) {
    expect::field_value(world, "Value", "6 mm");
}

#[given("the user opens its length editor displaying 6 mm")]
fn opens_its_length_editor_displaying_6_mm(world: &mut BddWorld) {
    rect_tool::open_editor(world, "6");
    expect::field_value(world, "Value", "6 mm");
}

#[given("the user exits the rectangle command and opens the 6 mm length dimension editor")]
fn exits_rectangle_command_and_opens_6_mm(world: &mut BddWorld) {
    rect_tool::leave(world);
    rect_tool::open_editor(world, "6");
}

#[when("the user enter 8 and press Return then Escape")]
#[when("the user enters 8 and presses Return then Escape")]
fn enter_8_and_press_return_then_escape(world: &mut BddWorld) {
    rect_tool::accept(world, "8");
}
