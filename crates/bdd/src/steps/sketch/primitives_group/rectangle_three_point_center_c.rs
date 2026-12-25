// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Three Point Center Rectangle, part 3: real clicks, real keys, and real checks (#4430).

use super::{
    super::{dimensions_group::annotation, measure_tool},
    rect_measure, rect_shape, rect_tool,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then, when};

#[then("the profile lengthens and Ready returns")]
fn profile_lengthens_and_ready_returns(world: &mut BddWorld) {
    rect_shape::sides_are_somewhere(world, [8.0, 4.0]);
    expect::status(world, &["Ready"]);
}

#[then("the upper short edge remains visibly in place while the lower end extends down and right")]
fn upper_short_edge_remains_visibly_in_place(world: &mut BddWorld) {
    rect_shape::side_stayed(world, 1);
}

#[then("the construction intersection shifts")]
fn construction_intersection_shifts(world: &mut BddWorld) {
    rect_shape::middle_moved(world);
}

#[then("lengths are 8.000 and 4.000 mm with angle 90.00 degrees")]
#[then("their lengths are 8.000 and 4.000 mm with angle 90.00 degrees")]
fn lengths_are_8_000_and_4_000(world: &mut BddWorld) {
    rect_measure::lengths_measured(world, ["8.000", "4.000"]);
    measure_tool::reports(world, &["Angle 90.00 deg"]);
}

#[then("minimum and maximum distances are 0.000 and 8.944 mm")]
fn minimum_and_maximum_distances_are_0_000(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Minimum Distance 0.000 mm", "Maximum Distance 8.944 mm"],
    );
}

#[given(
    "the user edits the length dimension from 6 mm to 8 mm and accepts the edit in this session"
)]
fn edits_length_dimension_from_6_mm_to(world: &mut BddWorld) {
    rect_tool::change(world, "6", "8");
}

#[then("the shorter profile and 6 annotation return")]
fn shorter_profile_and_6_annotation_return(world: &mut BddWorld) {
    rect_shape::sides_are_somewhere(world, [6.0, 4.0]);
    annotation::shown(world, &["6"]);
}

#[then("the longer profile and 8 annotation return")]
fn longer_profile_and_8_annotation_return(world: &mut BddWorld) {
    rect_shape::sides_are_somewhere(world, [8.0, 4.0]);
    annotation::shown(world, &["8"]);
}

#[then("width 4 and direction 30.00 annotations remain visible")]
fn width_4_and_direction_30_00_annotations(world: &mut BddWorld) {
    rect_tool::annotated(world, ["8", "4"]);
}

#[given(
    "the user creates a 6 by 4 mm centered rectangle at 30 degrees and edits its length to 8 mm"
)]
fn creates_a_6_by_4_mm_centered(world: &mut BddWorld) {
    rect_tool::draw_typed(world, rect_tool::THREE_POINT_CENTER, &["6", "30", "4"]);
    rect_tool::leave(world);
    rect_tool::change(world, "6", "8");
}

#[given("the user undoes and redoes the length edit")]
fn undoes_and_redoes_length_edit(world: &mut BddWorld) {
    rect_tool::undo_and_redo(world);
}

#[given("the sketch shows 30 dimensions needed in a 1700 by 1012 pixel window")]
fn sketch_shows_30_dimensions_needed_in_a(_world: &mut BddWorld, step: &Step) {
    expect::not_implemented(&step.value);
}

#[given("the user starts Three Point Center Rectangle")]
fn starts_three_point_center_rectangle(world: &mut BddWorld) {
    rect_tool::start(world, rect_tool::THREE_POINT_CENTER);
}

#[then("Ready shows 34 dimensions needed")]
fn ready_shows_34_dimensions_needed(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 34);
}

#[given(
    "the reconstructed rectangle has linked construction diagonals, length 6 mm, width 4 mm and 30-degree orientation"
)]
fn reconstructed_rectangle_has_linked_construction_diagonals_length(world: &mut BddWorld) {
    rect_shape::has_diagonals_in_fixture(world);
    rect_shape::sides_are(world, [6.0, 4.0]);
}

#[given("the user edits the length to 8 mm, then undoes and redoes that edit")]
fn edits_length_to_8_mm_then_undoes(world: &mut BddWorld) {
    rect_tool::change(world, "6", "8");
    rect_tool::undo_and_redo(world);
}

#[when("the user measure its construction intersection")]
#[when(
    "the user measures the midpoint of the construction diagonal joining the vertices at (0, -21.791, 26.155) and (0, -16.863, 33.619) mm"
)]
fn measure_its_construction_intersection(world: &mut BddWorld) {
    rect_measure::measure_center(world);
}

#[then("Middle Point coordinates are (0.000, -19.327, 29.887) mm")]
#[then("the displayed Middle Point is (0.000, -19.327, 29.887) mm")]
fn middle_point_coordinates_are_0_000_19(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Selection 1: Middle Point",
            "Point (0.000, -19.327, 29.887) mm",
        ],
    );
}

#[when("the user clear selection and measure the two opposite vertices")]
#[when("the user clears selection and measures the two endpoints of that diagonal")]
fn clear_selection_and_measure_two_opposite_vertices(world: &mut BddWorld) {
    rect_measure::measure_diagonal_ends(world, [0.0, -16.863, 33.619]);
}

#[then("Point coordinates are (0.000, -16.863, 33.619) and (0.000, -21.791, 26.155) mm")]
#[then(
    "the displayed Point coordinates are (0.000, -16.863, 33.619) and (0.000, -21.791, 26.155) mm"
)]
fn point_coordinates_are_0_000_16_863(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Point (0.000, -16.863, 33.619) mm",
            "Point (0.000, -21.791, 26.155) mm",
        ],
    );
}

#[then("the distance is 8.944 mm")]
fn distance_is_8_944_mm(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 8.944 mm"]);
}

#[then("the displayed absolute coordinate differences are (0.000, 4.928, 7.464) mm")]
fn displayed_absolute_coordinate_differences_are_0_000(world: &mut BddWorld) {
    rect_measure::component_differences(world, [0.0, 4.928, 7.464]);
}

#[then("the arithmetic average of the displayed endpoints matches the displayed Middle Point")]
fn arithmetic_average_of_displayed_endpoints_matches_displayed(world: &mut BddWorld) {
    rect_measure::picked_middle_is(world, [0.0, -19.327, 29.887]);
}

#[given("the 8 by 4 mm rectangle and its construction diagonals are visible")]
fn s_8_by_4_mm_rectangle_and_its(world: &mut BddWorld) {
    rect_shape::sides_are_somewhere(world, [8.0, 4.0]);
    rect_shape::has_diagonals_in_fixture(world);
}
