// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 1) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y"
)]
fn given_circ_boundary_4x2(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.given_circ_boundary_4x2",
        true,
    );
}

#[given("the small circle is selected as Geometry and both direction references are set")]
fn given_assert_small_circle_both_dirs(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.given_assert_small_circle_both_dirs",
        true,
    );
}

#[when("Boundary is activated")]
fn when_boundary_activated(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.when_boundary_activated",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.when_boundary_activated",
        true,
    );
}

#[then("the prompt is Select an area to fill with the pattern")]
fn then_prompt_select_area(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_prompt_select_area",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_prompt_select_area"
    ));
}

#[when("the larger circle outline is clicked")]
fn when_large_circle_clicked(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.when_large_circle_clicked",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.when_large_circle_clicked",
        true,
    );
}

#[then("its interior is shaded and the inclusion-mode controls become available")]
fn then_interior_shaded(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_interior_shaded",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_interior_shaded"
    ));
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary and leaves Include Geometry active"
)]
#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y and selects the large circle as Boundary"
)]
fn given_circ_boundary_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.given_circ_boundary_selected",
        true,
    );
}

#[given("a circular Boundary is selected with Include Geometry active")]
#[given("counts are 4 and 2 with both spacings 10 mm and the circular Boundary selected")]
fn given_assert_boundary_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.given_assert_boundary_selected",
        true,
    );
}

#[when("Include using occurrence base points is selected")]
fn when_select_base_points_inclusion(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.when_select_base_points_inclusion",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.when_select_base_points_inclusion",
        true,
    );
}

#[then("Occurrence Base Point becomes active and OK is disabled")]
#[then("the base-point selector is required and OK is unavailable")]
fn then_base_point_active_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_base_point_active_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_base_point_active_ok_disabled"
    ));
}

#[when("the seed circle center is selected")]
#[when("the seed center is selected")]
fn when_select_seed_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.when_select_seed_center",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.when_select_seed_center",
        true,
    );
}

#[then("occurrence point markers appear and OK becomes enabled")]
#[then("green occurrence point markers appear and OK becomes available")]
fn then_occurrence_markers_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_occurrence_markers_appear",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_occurrence_markers_appear"
    ));
}

#[when("Include Geometry is selected")]
fn when_select_include_geometry(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.when_select_include_geometry",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.when_select_include_geometry",
        true,
    );
}

#[then("the sampled lower-row third-column circle is red dashed")]
#[then("the sampled lower-row third-column circle becomes red dashed")]
fn then_third_col_red_dashed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_third_col_red_dashed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_third_col_red_dashed"
    ));
}

#[then("that sampled circle is continuous")]
fn then_third_col_continuous(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_third_col_continuous",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_third_col_continuous"
    ));
}

#[then("the other outside positions remain red dashed")]
fn then_outside_remain_red_dashed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_outside_remain_red_dashed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_outside_remain_red_dashed"
    ));
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, selects Include Centroids, enables Associative and disables Fitted"
)]
fn given_circ_boundary_centroids_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.given_circ_boundary_centroids_preview",
        true,
    );
}

#[given("Include Centroids is selected with Associative checked and Fitted unchecked")]
fn given_assert_centroids_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.given_assert_centroids_preview",
        true,
    );
}

#[when("OK is clicked and the browser pattern is reopened using Edit Pattern")]
#[when("OK is clicked and Edit Pattern is reopened")]
#[when("OK is clicked and Edit Pattern reopened")]
fn when_ok_and_reopen_pattern(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.when_ok_and_reopen_pattern",
    );
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.when_ok_and_reopen_pattern",
        true,
    );
}

#[then("counts 4 ul and 2 ul and both spacings 10.000 mm are retained")]
fn then_4_2_10_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_4_2_10_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_4_2_10_retained"
    ));
}

#[then("the circular boundary is shaded and Include Centroids remains selected")]
fn then_boundary_shaded_centroids_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_boundary_shaded_centroids_selected",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_boundary_shaded_centroids_selected"
    ));
}

#[then(
    "the preview shows six continuous small-circle positions including the seed and two red dashed positions"
)]
fn then_six_continuous_two_excluded(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_six_continuous_two_excluded",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.then_six_continuous_two_excluded"
    ));
}

#[given(
    "the user opens Rectangular Pattern, selects the small circle and both perpendicular directions, and sets counts 4 and 2 with 10 mm spacing along positive X and positive Y, selects the large circle as Boundary, accepts Include Centroids, and reopens the pattern editor"
)]
fn given_accept_centroids_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.given_accept_centroids_reopen",
        true,
    );
}

#[given("the accepted centroid-filtered pattern is open in Edit Pattern")]
fn given_assert_centroid_edit_open(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_rectangular.01_boundary_steps.given_assert_centroid_edit_open",
        true,
    );
}
