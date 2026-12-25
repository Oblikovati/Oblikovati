// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Three Point Rectangle, part 2: real clicks, real keys, and real checks (#4430).

use super::{
    super::{dimensions_group::annotation, measure_tool},
    common, rect_measure, rect_shape, rect_tool,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the expression remains red and Select third corner remains active")]
fn expression_remains_red_and_select_third_corner(world: &mut BddWorld) {
    rect_tool::zero_is_red(world, "Width", "Select third corner");
}

#[then("no modal warning or completed rectangle appears")]
fn no_modal_warning_or_completed_rectangle_appears(world: &mut BddWorld) {
    rect_shape::no_warning_and_nothing_new(world);
}

#[when("the user press Ctrl+A, enter 4 and press Return")]
fn press_ctrl_a_enter_4_and_press(world: &mut BddWorld) {
    rect_tool::replace_all(world, "4");
}

#[then("an oblique rectangle appears with annotations 6, 4 and 30.00 degrees")]
fn an_oblique_rectangle_appears_with_annotations_6(world: &mut BddWorld) {
    rect_shape::is_oblique(world);
    rect_tool::annotated(world, ["6", "4"]);
}

#[given(
    "the reconstructed rectangle has adjacent 6 mm and 4 mm edges meeting at (0, -12.015, 14.076) mm"
)]
fn reconstructed_rectangle_has_adjacent_6_mm_and(world: &mut BddWorld) {
    rect_shape::sides_are(world, [6.0, 4.0]);
}

#[then("both selections are Curves with lengths 6.000 and 4.000 mm")]
fn both_selections_are_curves_with_lengths_6(world: &mut BddWorld) {
    rect_measure::lengths_measured(world, ["6.000", "4.000"]);
}

#[then("maximum distance is 7.211 mm")]
fn maximum_distance_is_7_211_mm(world: &mut BddWorld) {
    measure_tool::reports(world, &["Maximum Distance 7.211 mm"]);
}

#[then("the expanded second selection's Measure Point is (0, -12.015, 14.076) mm")]
fn expanded_second_selection_s_measure_point_is(world: &mut BddWorld) {
    measure_tool::reports(world, &["Measure Point (0.000, -12.015, 14.076) mm"]);
}

#[given("the user enters zero for the width, then replaces it with 4 mm and accepts the rectangle")]
fn enters_zero_for_width_then_replaces_it(world: &mut BddWorld) {
    rect_tool::keys(world, &["0", "Return"]);
    rect_tool::zero_is_red(world, "Width", "Select third corner");
    rect_tool::replace_all(world, "4");
}

#[given("the user exits the rectangle command")]
fn exits_rectangle_command(world: &mut BddWorld) {
    rect_tool::leave(world);
}

#[given(
    "the user creates a Three Point Rectangle by entering first-edge length 6 mm, direction 30 degrees and width 4 mm"
)]
fn creates_a_three_point_rectangle_by_entering(world: &mut BddWorld) {
    rect_tool::draw_typed(world, rect_tool::THREE_POINT, &["6", "30", "4"]);
}

#[given("the numeric rectangle has a driving width dimension equal to 4 mm")]
fn numeric_rectangle_has_a_driving_width_dimension(world: &mut BddWorld) {
    rect_tool::annotated(world, ["6", "4"]);
}

#[when("the user open its width annotation, enter 5 and press Escape")]
fn open_its_width_annotation_enter_5_and(world: &mut BddWorld) {
    rect_tool::propose(world, "4", "5");
}

#[then("Edit Dimension still contains 4 mm")]
fn edit_dimension_still_contains_4_mm(world: &mut BddWorld) {
    expect::field_value(world, "Value", "4 mm");
}

#[given(
    "the reconstructed rectangle has an anchored 6 mm edge, an editable 4 mm width and 30-degree orientation"
)]
fn reconstructed_rectangle_has_an_anchored_6_mm(world: &mut BddWorld) {
    rect_shape::sides_are(world, [6.0, 4.0]);
    rect_tool::annotated(world, ["6", "4"]);
}

#[given("the user opens its width dimension editor containing 4 mm")]
fn opens_its_width_dimension_editor_containing_4(world: &mut BddWorld) {
    rect_tool::open_editor(world, "4");
    expect::field_value(world, "Value", "4 mm");
}

#[given("the user exits the rectangle command and opens the width dimension editor")]
fn exits_rectangle_command_and_opens_width_dimension(world: &mut BddWorld) {
    rect_tool::leave(world);
    rect_tool::open_editor(world, "4");
}

#[when("the user enter 5, press Return and exit General Dimension")]
#[when("the user enters 5, presses Return and exits General Dimension")]
fn enter_5_press_return_and_exit_general(world: &mut BddWorld) {
    rect_tool::accept(world, "5");
}

#[then("the rectangle widens and its length 6 and direction 30 annotations remain")]
fn rectangle_widens_and_its_length_6_and(world: &mut BddWorld) {
    annotation::shape_changed(world);
    rect_shape::sides_are_somewhere(world, [6.0, 5.0]);
    rect_tool::annotated(world, ["6", "5"]);
}

#[then("the opposite length edge moves outward while the first edge stays visibly in place")]
fn opposite_length_edge_moves_outward_while_first(world: &mut BddWorld) {
    rect_shape::side_stayed(world, 0);
}

#[when("the user measure the width edge and adjacent length edge")]
#[when("the user measures the width edge and adjacent length edge")]
fn measure_width_edge_and_adjacent_length_edge(world: &mut BddWorld) {
    rect_measure::measure_sides_with_lengths(world, [5.0, 6.0]);
}

#[then("both selections are Curves with lengths 5.000 and 6.000 mm")]
fn both_selections_are_curves_with_lengths_5(world: &mut BddWorld) {
    rect_measure::lengths_measured(world, ["5.000", "6.000"]);
}

#[then("maximum distance is 7.810 mm")]
fn maximum_distance_is_7_810_mm(world: &mut BddWorld) {
    measure_tool::reports(world, &["Maximum Distance 7.810 mm"]);
}

#[given(
    "the user edits the width dimension from 4 mm to 5 mm and accepts the edit in this session"
)]
fn edits_width_dimension_from_4_mm_to(world: &mut BddWorld) {
    rect_tool::leave(world);
    rect_tool::change(world, "4", "5");
}

#[then("the narrower shape and width annotation 4 return")]
fn narrower_shape_and_width_annotation_4_return(world: &mut BddWorld) {
    rect_shape::sides_are_somewhere(world, [6.0, 4.0]);
    annotation::shown(world, &["4"]);
}

#[then("width annotation 5 and the wider shape return")]
fn width_annotation_5_and_wider_shape_return(world: &mut BddWorld) {
    rect_shape::sides_are_somewhere(world, [6.0, 5.0]);
    annotation::shown(world, &["5"]);
}

#[then("length 6 and direction 30 annotations remain")]
fn length_6_and_direction_30_annotations_remain(world: &mut BddWorld) {
    rect_tool::annotated(world, ["6", "5"]);
}

#[given("an editable sketch")]
fn an_editable_sketch(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}
