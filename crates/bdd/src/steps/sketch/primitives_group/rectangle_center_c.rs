// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Two Point Center Rectangle, part 3: real clicks, real keys, and real checks (#4430).

use super::{
    super::{dimensions_group::annotation, measure_tool},
    rect_measure, rect_shape, rect_tool,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("The MCAD Software selects the opposite lower-right corner")]
fn selects_opposite_lower_right_corner(world: &mut BddWorld) {
    rect_measure::click_view_corner(world, [1.0, -1.0]);
}

#[then("their Point coordinates are (0,-14.513,6.675) and (0,-20.513,2.675) mm")]
fn their_point_coordinates_are_0_14_513(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Point (0.000, -14.513, 6.675) mm",
            "Point (0.000, -20.513, 2.675) mm",
        ],
    );
}

#[then("the corner distance is 7.211 mm with displayed component differences 0, 6 and 4 mm")]
fn corner_distance_is_7_211_mm_with(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 7.211 mm"]);
    rect_measure::component_differences(world, [0.0, 6.0, 4.0]);
}

#[then("the opposite-corner arithmetic midpoint equals the measured center at displayed precision")]
fn opposite_corner_arithmetic_midpoint_equals_measured_center(world: &mut BddWorld) {
    rect_measure::picked_middle_is(world, [0.0, -17.513, 4.675]);
}

#[when(
    "The MCAD Software creates a numeric centered rectangle with sizes 6 and 4, then presses Ctrl+Z"
)]
fn creates_a_numeric_centered_rectangle_with_sizes(world: &mut BddWorld) {
    rect_tool::draw_typed(world, rect_tool::CENTER, &["6", "4"]);
    annotation::shown(world, &["6", "4"]);
    rect_tool::leave_and_undo(world);
}

#[then("its sides, construction diagonals and size dimensions disappear")]
fn its_sides_construction_diagonals_and_size_dimensions(world: &mut BddWorld) {
    rect_shape::nothing_new(world);
    annotation::absent(world, "6");
    annotation::absent(world, "4");
}

#[then("the rectangle and its annotations return")]
fn rectangle_and_its_annotations_return(world: &mut BddWorld) {
    rect_shape::has_diagonals(world);
    annotation::shown(world, &["6", "4"]);
}

#[when("The MCAD Software opens its height annotation, enters 8 and presses Escape")]
fn opens_its_height_annotation_enters_8_and(world: &mut BddWorld) {
    rect_tool::propose(world, "6", "8");
}

#[when("The MCAD Software reopens the annotation")]
fn reopens_annotation(world: &mut BddWorld) {
    rect_tool::reopen(world);
}

#[given("the earlier measured center is (0,-17.513,4.675) mm")]
fn earlier_measured_center_is_0_17_513(world: &mut BddWorld) {
    rect_measure::measure_center(world);
    measure_tool::reports(world, &["Point (0.000, -17.513, 4.675) mm"]);
    measure_tool::close(world);
}

#[when(
    "The MCAD Software opens the height annotation, enters 8, presses Return and exits General Dimension"
)]
#[when(
    "The MCAD Software opens the height annotation, changes it from 6 to 8 mm, and exits General Dimension"
)]
fn opens_height_annotation_enters_8_presses_return(world: &mut BddWorld) {
    rect_tool::change(world, "6", "8");
}

#[then("the top edge and diagonal intersection move upward visibly")]
fn top_edge_and_diagonal_intersection_move_upward(world: &mut BddWorld) {
    rect_shape::top_and_middle_rose(world);
}

#[then("the bottom edge remains visibly in place")]
fn bottom_edge_remains_visibly_in_place(world: &mut BddWorld) {
    rect_shape::bottom_stayed(world);
}

#[then("Measure reports center Point (0,-16.513,4.675) mm")]
fn measure_reports_center_point_0_16_513(world: &mut BddWorld) {
    measure_tool::reports(world, &["Point (0.000, -16.513, 4.675) mm"]);
}

#[then("its Y coordinate has increased by 1.000 mm at displayed precision")]
fn its_y_coordinate_has_increased_by_1(world: &mut BddWorld) {
    rect_shape::middle_rose_by(world, 1.0);
}

#[when("The MCAD Software clears the selection and selects the vertical edge")]
fn clears_selection_and_selects_vertical_edge(world: &mut BddWorld) {
    rect_measure::measure_vertical(world);
}

#[then("the selected vertical Curve length is 8.000 mm")]
fn selected_vertical_curve_length_is_8_000(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve", "Length 8.000 mm"]);
}

#[then("width annotation 4 and construction diagonals remain visible")]
fn width_annotation_4_and_construction_diagonals_remain(world: &mut BddWorld) {
    annotation::shown(world, &["4"]);
    rect_shape::has_diagonals_in_fixture(world);
}

#[then("height annotation 6 and the shorter shape return")]
fn height_annotation_6_and_shorter_shape_return(world: &mut BddWorld) {
    annotation::shown(world, &["6"]);
    rect_shape::sides_along_axes(world, [6.0, 4.0]);
}

#[then("height annotation 8 and the taller shape return")]
fn height_annotation_8_and_taller_shape_return(world: &mut BddWorld) {
    annotation::shown(world, &["8"]);
    rect_shape::sides_along_axes(world, [8.0, 4.0]);
}

#[then("the center-marker location changes with the shape while width annotation 4 remains")]
fn center_marker_location_changes_with_shape_while(world: &mut BddWorld) {
    rect_shape::middle_rose_by(world, 1.0);
    annotation::shown(world, &["4"]);
}
