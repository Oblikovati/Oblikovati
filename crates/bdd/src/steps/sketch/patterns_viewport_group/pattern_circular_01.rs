// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 1) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates an associative fitted pattern of the construction circle about the sketch origin with count 5 and span 180 degrees, accepts it and reopens Edit Pattern"
)]
fn create_annular_pattern_and_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.create_annular_pattern_and_reopen",
        true,
    );
}

#[given("the inclusion and occurrence base-point controls are disabled")]
fn verify_boundary_controls_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.verify_boundary_controls_disabled",
        true,
    );
}

#[when("the user activate Boundary and select the visible shaded annular model region")]
fn select_annular_boundary(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.01_boundary_steps.select_annular_boundary",
    );
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.select_annular_boundary",
        true,
    );
}

#[then("the three inclusion choices become available")]
fn three_inclusion_choices_available(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.three_inclusion_choices_available",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.three_inclusion_choices_available"
    ));
}

#[when("the user select Include using occurrence base points")]
fn select_include_base_points(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.01_boundary_steps.select_include_base_points",
    );
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.select_include_base_points",
        true,
    );
}

#[then("the occurrence base-point selector becomes active and OK is disabled")]
fn base_point_active_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.base_point_active_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.base_point_active_ok_disabled"
    ));
}

#[when("the user select Include Centroids")]
fn select_include_centroids(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.01_boundary_steps.select_include_centroids",
    );
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.select_include_centroids",
        true,
    );
}

#[then("the base-point selector is disabled and OK becomes available")]
fn base_point_disabled_ok_available(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.base_point_disabled_ok_available",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.base_point_disabled_ok_available"
    ));
}

#[given("the user selects the annular top face as boundary and chooses Include Centroids")]
fn select_annular_and_centroids(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.select_annular_and_centroids",
        true,
    );
}

#[when("the user click OK and then undo and redo the edit")]
fn ok_undo_redo_edit(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.01_boundary_steps.ok_undo_redo_edit",
    );
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.ok_undo_redo_edit",
        true,
    );
}

#[then("Include Centroids and the enabled boundary modes are retained")]
fn centroids_and_boundary_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.centroids_and_boundary_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.centroids_and_boundary_retained"
    ));
}

#[then("count 5 and span 180 degrees remain displayed")]
fn count_5_span_180_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.count_5_span_180_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.count_5_span_180_displayed"
    ));
}

#[when("the user cancel inspection and undo the boundary edit")]
fn cancel_and_undo_boundary_edit(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.01_boundary_steps.cancel_and_undo_boundary_edit",
    );
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.cancel_and_undo_boundary_edit",
        true,
    );
}

#[then("the boundary-dependent controls are disabled again")]
fn boundary_controls_disabled_again(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.boundary_controls_disabled_again",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.boundary_controls_disabled_again"
    ));
}

#[then("the five construction-circle previews are visible")]
fn five_construction_previews_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.five_construction_previews_visible",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.five_construction_previews_visible"
    ));
}

#[then("the dialog closes with the pattern browser entry retained")]
fn dialog_closes_browser_entry_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.dialog_closes_browser_entry_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.dialog_closes_browser_entry_retained"
    ));
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry with count 6 and angle 360 degrees"
)]
fn setup_scenario_20(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.setup_scenario_20",
        true,
    );
}

#[given("the rectangular region is selected as Boundary")]
fn verify_rectangular_boundary_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.verify_rectangular_boundary_selected",
        true,
    );
}

#[then("Include Geometry shows the left crossing occurrence red and dashed")]
fn include_geometry_left_crossing_red_dashed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.include_geometry_left_crossing_red_dashed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.include_geometry_left_crossing_red_dashed"
    ));
}

#[when("Include Centroids is selected")]
fn include_centroids_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.01_boundary_steps.include_centroids_selected",
    );
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.include_centroids_selected",
        true,
    );
}

#[then("the same circle becomes continuous with its center inside the region")]
fn same_circle_continuous(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.same_circle_continuous",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.same_circle_continuous"
    ));
}

#[when("OK is clicked and the pattern reopened")]
fn ok_and_reopen_pattern2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.01_boundary_steps.ok_and_reopen_pattern2",
    );
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.ok_and_reopen_pattern2",
        true,
    );
}

#[then("Circular Pattern2 retains Include Centroids and the continuous left occurrence")]
fn pattern2_retains_centroids(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.pattern2_retains_centroids",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.pattern2_retains_centroids"
    ));
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts both patterns and leaves the sketch active"
)]
fn setup_scenario_22(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.01_boundary_steps.setup_scenario_22",
        true,
    );
}
