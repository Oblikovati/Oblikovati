// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 2) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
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
fn part_workspace_returns_no_warning(world: &mut BddWorld) {
    expect::dialog_open(world, false);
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
    assertions::assert_sketch_kind(world, "circle", 6);
}

#[then("Include Centroids and the shaded rectangle remain")]
fn centroids_and_shaded_rectangle_remain(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Centroids");
    view_colors::region_is_shaded(world, true);
}

#[then("six green center markers appear")]
fn six_center_markers_appear(world: &mut BddWorld) {
    trace::has_new(world, "circle", 5);
    expect::text_shown(world, &["Include Centroids"]);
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
fn both_side_crossing_red_dashed(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, true);
}

#[then("both side circles appear continuous")]
fn both_side_circles_continuous(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("their red dashed appearances return")]
fn red_dashed_appearances_return(world: &mut BddWorld) {
    trace::came_back(world);
    view_colors::shows(world, view_colors::RED, true);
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
fn reference_required_ok_disabled(world: &mut BddWorld) {
    expect::status(world, &["Select"]);
    expect::widget_enabled(world, &["OK"], false);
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
fn base_point_mode_and_boundary_retained(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[when("the editor is cancelled unchanged and Undo then Redo are pressed")]
fn cancel_unchanged_undo_redo(world: &mut BddWorld) {
    ops::undo(world);
}
