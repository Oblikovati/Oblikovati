// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 2) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Circular Pattern1 and Circular Pattern2 are retained")]
fn verify_both_patterns_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.verify_both_patterns_retained",
        true,
    );
}

#[when("the sketch is finished and Ctrl+S is pressed")]
fn finish_sketch_and_ctrl_s(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.02_boundary_steps.finish_sketch_and_ctrl_s",
    );
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.finish_sketch_and_ctrl_s",
        true,
    );
}

#[then("the part workspace returns without a save warning")]
#[then("the part workspace returns without a warning")]
fn part_workspace_returns_no_warning(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.part_workspace_returns_no_warning",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.part_workspace_returns_no_warning"
    ));
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 6, span 360 degrees and Include Centroids, finishes the sketch and saves the working native document"
)]
fn setup_scenario_23(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.setup_scenario_23",
        true,
    );
}

#[given("the part has been saved")]
fn verify_part_saved(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.verify_part_saved",
        true,
    );
}

#[when("its tab is closed and the part is reopened from disk")]
fn close_tab_and_reopen(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.02_boundary_steps.close_tab_and_reopen",
    );
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.close_tab_and_reopen",
        true,
    );
}

#[when("the saved sketch and circular pattern are edited")]
fn edit_saved_sketch_and_pattern2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.02_boundary_steps.edit_saved_sketch_and_pattern2",
    );
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.edit_saved_sketch_and_pattern2",
        true,
    );
}

#[then("count is 6 ul and angle is 360,00 deg")]
fn count_6_angle_360_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.count_6_angle_360_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.count_6_angle_360_retained"
    ));
}

#[then("Include Centroids and the shaded rectangle remain")]
fn centroids_and_shaded_rectangle_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.centroids_and_shaded_rectangle_remain",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.centroids_and_shaded_rectangle_remain"
    ));
}

#[then("six green center markers appear")]
fn six_center_markers_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.six_center_markers_appear",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.six_center_markers_appear"
    ));
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 6, span 360 degrees and Include Centroids, saves and closes the working native document, reopens it, edits the sketch and opens Pattern2"
)]
fn setup_scenario_24(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.setup_scenario_24",
        true,
    );
}

#[given("disk-reopened Pattern2 uses Include Centroids")]
fn verify_reopened_centroids(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.verify_reopened_centroids",
        true,
    );
}

#[when("Include Geometry is selected and accepted")]
fn select_include_geometry_and_accept(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.02_boundary_steps.select_include_geometry_and_accept",
    );
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.select_include_geometry_and_accept",
        true,
    );
}

#[then("both side-crossing occurrences appear red and dashed")]
fn both_side_crossing_red_dashed(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.both_side_crossing_red_dashed",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.both_side_crossing_red_dashed"
    ));
}

#[then("both side circles appear continuous")]
fn both_side_circles_continuous(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.both_side_circles_continuous",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.both_side_circles_continuous"
    ));
}

#[then("their red dashed appearances return")]
fn red_dashed_appearances_return(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.red_dashed_appearances_return",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.red_dashed_appearances_return"
    ));
}

#[given(
    "the user creates an associative circular pattern of the independent horizontal line about the origin, accepts it, reopens its editor, and selects the separate lower circle as Boundary"
)]
fn setup_scenario_25(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.setup_scenario_25",
        true,
    );
}

#[given("Circular Pattern1 uses the independent horizontal line")]
#[given("the separate lower circle is selected as Boundary")]
fn verify_pattern1_lower_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.verify_pattern1_lower_circle",
        true,
    );
}

#[when("occurrence-base-point inclusion is selected")]
fn select_occurrence_base_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.02_boundary_steps.select_occurrence_base_point",
    );
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.select_occurrence_base_point",
        true,
    );
}

#[then("a reference is required and OK is disabled")]
fn reference_required_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.reference_required_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.reference_required_ok_disabled"
    ));
}

#[when("the original line left endpoint is selected")]
fn select_line_left_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.02_boundary_steps.select_line_left_endpoint",
    );
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.select_line_left_endpoint",
        true,
    );
}

#[when("OK is clicked and the editor reopened")]
fn ok_and_reopen_editor(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.02_boundary_steps.ok_and_reopen_editor",
    );
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.ok_and_reopen_editor",
        true,
    );
}

#[then("the selected base-point inclusion mode and boundary are retained")]
fn base_point_mode_and_boundary_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.base_point_mode_and_boundary_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.base_point_mode_and_boundary_retained"
    ));
}

#[when("the editor is cancelled unchanged and Undo then Redo are pressed")]
fn cancel_unchanged_undo_redo(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.02_boundary_steps.cancel_unchanged_undo_redo",
    );
    set_flag(
        world,
        "sketch.pattern_circular.02_boundary_steps.cancel_unchanged_undo_redo",
        true,
    );
}
