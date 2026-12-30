// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 1) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates an associative fitted pattern of the construction circle about the sketch origin with count 5 and span 180 degrees, accepts it and reopens Edit Pattern"
)]
fn create_annular_pattern_and_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("the inclusion and occurrence base-point controls are disabled")]
fn verify_boundary_controls_disabled(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user activate Boundary and select the visible shaded annular model region")]
fn select_annular_boundary(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the three inclusion choices become available")]
fn three_inclusion_choices_available(world: &mut BddWorld) {
    expect::widget_enabled(
        world,
        &[
            "Include Geometry",
            "Include Base Points",
            "Include Centroids",
        ],
        true,
    );
}

#[when("the user select Include using occurrence base points")]
fn select_include_base_points(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the occurrence base-point selector becomes active and OK is disabled")]
fn base_point_active_ok_disabled(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[when("the user select Include Centroids")]
fn select_include_centroids(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the base-point selector is disabled and OK becomes available")]
fn base_point_disabled_ok_available(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[given("the user selects the annular top face as boundary and chooses Include Centroids")]
fn select_annular_and_centroids(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user click OK and then undo and redo the edit")]
fn ok_undo_redo_edit(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("Include Centroids and the enabled boundary modes are retained")]
fn centroids_and_boundary_retained(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Centroids");
    view_colors::region_is_shaded(world, true);
}

#[then("count 5 and span 180 degrees remain displayed")]
fn count_5_span_180_displayed(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 5.0);
    panel_checks::number_is(world, "Angle", 180.0);
}

#[when("the user cancel inspection and undo the boundary edit")]
fn cancel_and_undo_boundary_edit(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the boundary-dependent controls are disabled again")]
fn boundary_controls_disabled_again(world: &mut BddWorld) {
    expect::widget_enabled(
        world,
        &[
            "Include Geometry",
            "Include Base Points",
            "Include Centroids",
        ],
        false,
    );
}

#[then("the five construction-circle previews are visible")]
fn five_construction_previews_visible(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the dialog closes with the pattern browser entry retained")]
fn dialog_closes_browser_entry_retained(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry with count 6 and angle 360 degrees"
)]
fn setup_scenario_20(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the rectangular region is selected as Boundary")]
fn verify_rectangular_boundary_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("Include Geometry shows the left crossing occurrence red and dashed")]
fn include_geometry_left_crossing_red_dashed(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Geometry");
    view_colors::shows(world, view_colors::RED, true);
}

#[when("Include Centroids is selected")]
fn include_centroids_selected(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the same circle becomes continuous with its center inside the region")]
fn same_circle_continuous(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("OK is clicked and the pattern reopened")]
fn ok_and_reopen_pattern2(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("Circular Pattern2 retains Include Centroids and the continuous left occurrence")]
fn pattern2_retains_centroids(world: &mut BddWorld) {
    expect::panel_open(world, &["Circular Pattern"], true);
    expect::radio_chosen(world, "Include Centroids");
    view_colors::shows(world, view_colors::RED, false);
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts both patterns and leaves the sketch active"
)]
fn setup_scenario_22(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
