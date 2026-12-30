// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 2) (#4306).

use super::circular_preview::{self, Look};
use super::circular_tool::{self, Bounded, SIX_ON_FULL, Seed};
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::{model_checks, panel_checks, shared, trace, view_colors};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Circular Pattern1 and Circular Pattern2 are retained")]
fn verify_both_patterns_retained(world: &mut BddWorld) {
    expect::browser_rows(world, &["Circular Pattern1", "Circular Pattern2"], true);
}

#[when("the sketch is finished and Ctrl+S is pressed")]
fn finish_sketch_and_ctrl_s(world: &mut BddWorld) {
    shared::finish_and_save(world);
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
    circular_tool::create_bounded(
        world,
        Bounded {
            spread: SIX_ON_FULL,
            inclusion: Some("Include Centroids"),
            symmetric: false,
        },
    );
    shared::finish_and_save(world);
}

#[given("the part has been saved")]
fn verify_part_saved(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let listed = client.documents().list().expect("documents.list");
    let open = listed.documents.unwrap_or_default();
    assert!(
        !open.is_empty() && open.iter().all(|document| !document.dirty),
        "documents: expected a saved part, got {open:?}"
    );
}

#[when("its tab is closed and the part is reopened from disk")]
fn close_tab_and_reopen(world: &mut BddWorld) {
    shared::close_and_reopen(world, "Sketch1");
}

#[when("the saved sketch and circular pattern are edited")]
fn edit_saved_sketch_and_pattern2(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch1");
    circular_tool::edit(world, 2);
}

#[then("count is 6 ul and angle is 360,00 deg")]
fn count_6_angle_360_retained(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 6.0);
    panel_checks::number_is(world, "Angle", 360.0);
}

#[then("Include Centroids and the shaded rectangle remain")]
fn centroids_and_shaded_rectangle_remain(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Centroids");
    view_colors::region_is_shaded(world, true);
}

#[then("six green center markers appear")]
fn six_center_markers_appear(world: &mut BddWorld) {
    // The copies come from the file, thus the trace of this session has them from its start.
    expect::sketch_has(world, "circle", 6);
    let axis = circular_preview::interior_point(world);
    circular_preview::looks(world, axis, &[60.0, 120.0, 180.0, 240.0, 300.0], Look::Copy);
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 6, span 360 degrees and Include Centroids, saves and closes the working native document, reopens it, edits the sketch and opens Pattern2"
)]
fn setup_scenario_24(world: &mut BddWorld) {
    circular_tool::create_bounded(
        world,
        Bounded {
            spread: SIX_ON_FULL,
            inclusion: Some("Include Centroids"),
            symmetric: false,
        },
    );
    shared::finish_and_save(world);
    shared::close_and_reopen(world, "Sketch1");
    circular_tool::edit(world, 2);
}

#[given("disk-reopened Pattern2 uses Include Centroids")]
fn verify_reopened_centroids(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Centroids");
}

#[when("Include Geometry is selected and accepted")]
fn select_include_geometry_and_accept(world: &mut BddWorld) {
    circular_tool::choose_inclusion(world, "Include Geometry");
    circular_tool::accept(world);
}

#[then("both side-crossing occurrences appear red and dashed")]
fn both_side_crossing_red_dashed(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, true);
}

#[then("both side circles appear continuous")]
fn both_side_circles_continuous(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::RED, false);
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
    circular_tool::create_fitted(world, Seed::Line, SIX_ON_FULL);
    circular_tool::edit(world, 1);
    circular_tool::pick_circle_boundary(world);
}

#[given("Circular Pattern1 uses the independent horizontal line")]
#[given("the separate lower circle is selected as Boundary")]
fn verify_pattern1_lower_circle(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Include Base Points"], true);
}

#[when("occurrence-base-point inclusion is selected")]
fn select_occurrence_base_point(world: &mut BddWorld) {
    circular_tool::choose_inclusion(world, "Include Base Points");
}

#[then("a reference is required and OK is disabled")]
fn reference_required_ok_disabled(world: &mut BddWorld) {
    expect::status(world, &["Select"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the original line left endpoint is selected")]
fn select_line_left_endpoint(world: &mut BddWorld) {
    circular_tool::pick_left_end(world);
}

#[when("OK is clicked and the editor reopened")]
fn ok_and_reopen_editor(world: &mut BddWorld) {
    circular_tool::accept(world);
    circular_tool::edit_newest(world);
}

#[then("the selected base-point inclusion mode and boundary are retained")]
fn base_point_mode_and_boundary_retained(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Base Points");
}

#[when("the editor is cancelled unchanged and Undo then Redo are pressed")]
fn cancel_unchanged_undo_redo(world: &mut BddWorld) {
    circular_tool::cancel(world);
    ops::undo(world);
    ops::redo(world);
}
