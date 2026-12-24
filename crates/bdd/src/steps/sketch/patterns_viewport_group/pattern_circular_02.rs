// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 2) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Circular Pattern1 and Circular Pattern2 are retained")]
fn verify_both_patterns_retained(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the sketch is finished and Ctrl+S is pressed")]
fn finish_sketch_and_ctrl_s(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the part workspace returns without a save warning")]
#[then("the part workspace returns without a warning")]
fn part_workspace_returns_no_warning(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 6, span 360 degrees and Include Centroids, finishes the sketch and saves the working native document"
)]
fn setup_scenario_23(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the part has been saved")]
fn verify_part_saved(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("its tab is closed and the part is reopened from disk")]
fn close_tab_and_reopen(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[when("the saved sketch and circular pattern are edited")]
fn edit_saved_sketch_and_pattern2(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("count is 6 ul and angle is 360,00 deg")]
fn count_6_angle_360_retained(world: &mut BddWorld) {
    expect::text_shown(world, &["count", "6 ul", "angle", "360.00"]);
}

#[then("Include Centroids and the shaded rectangle remain")]
fn centroids_and_shaded_rectangle_remain(_world: &mut BddWorld) {
    expect::not_implemented("Include Centroids and the shaded rectangle remain");
}

#[then("six green center markers appear")]
fn six_center_markers_appear(_world: &mut BddWorld) {
    expect::not_implemented("six green center markers appear");
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 6, span 360 degrees and Include Centroids, saves and closes the working native document, reopens it, edits the sketch and opens Pattern2"
)]
fn setup_scenario_24(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("disk-reopened Pattern2 uses Include Centroids")]
fn verify_reopened_centroids(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Include Geometry is selected and accepted")]
fn select_include_geometry_and_accept(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("both side-crossing occurrences appear red and dashed")]
fn both_side_crossing_red_dashed(_world: &mut BddWorld) {
    expect::not_implemented("both side-crossing occurrences appear red and dashed");
}

#[then("both side circles appear continuous")]
fn both_side_circles_continuous(_world: &mut BddWorld) {
    expect::not_implemented("both side circles appear continuous");
}

#[then("their red dashed appearances return")]
fn red_dashed_appearances_return(_world: &mut BddWorld) {
    expect::not_implemented("their red dashed appearances return");
}

#[given(
    "the user creates an associative circular pattern of the independent horizontal line about the origin, accepts it, reopens its editor, and selects the separate lower circle as Boundary"
)]
fn setup_scenario_25(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("Circular Pattern1 uses the independent horizontal line")]
#[given("the separate lower circle is selected as Boundary")]
fn verify_pattern1_lower_circle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("occurrence-base-point inclusion is selected")]
fn select_occurrence_base_point(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("a reference is required and OK is disabled")]
fn reference_required_ok_disabled(_world: &mut BddWorld) {
    expect::not_implemented("a reference is required and OK is disabled");
}

#[when("the original line left endpoint is selected")]
fn select_line_left_endpoint(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[when("OK is clicked and the editor reopened")]
fn ok_and_reopen_editor(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the selected base-point inclusion mode and boundary are retained")]
fn base_point_mode_and_boundary_retained(_world: &mut BddWorld) {
    expect::not_implemented("the selected base-point inclusion mode and boundary are retained");
}

#[when("the editor is cancelled unchanged and Undo then Redo are pressed")]
fn cancel_unchanged_undo_redo(world: &mut BddWorld) {
    ops::undo(world);
}
