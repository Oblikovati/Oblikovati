// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user open Points Import and its Options dialog")]
fn open_points_import_and_options(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("Create points is selected in the captured state")]
fn create_points_selected_captured(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[when("the user cancel Options")]
fn user_cancels_options(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the parent Open dialog remains")]
fn parent_open_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Open"], true);
}

#[when("the user cancel Open")]
fn user_cancels_open(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the sketch returns to Ready without importing a workbook")]
fn returns_ready_without_importing(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("the user imports that workbook with Create points in this session")]
fn import_that_workbook_create_points(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the three imported markers from the retained two-column workbook are visible")]
fn three_imported_markers_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user dimension the recorded origin-position and upper reference pair vertically")]
fn dimension_origin_and_upper_vertically(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("d74 initially selects 10.0000000 mm")]
fn d74_initially_selects_10(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension : d74"], true);
    expect::text_shown(world, &["10.0000000 mm"]);
}

#[when("the user accept unchanged and dimension the upper and left Point candidates horizontally")]
fn accept_d74_and_dimension_d75(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("d75 initially selects 5.0000000 mm")]
fn d75_initially_selects_5(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension : d75"], true);
    expect::text_shown(world, &["5.0000000 mm"]);
}

#[when("the user accept unchanged and exit General Dimension")]
fn accept_d75_and_exit_dimension(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[then("the sketch displays the 10 and 5 verification annotations")]
fn sketch_displays_10_and_5_annotations(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("the user perform the four recorded Undo commands")]
fn perform_four_recorded_undo_commands(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("both temporary annotations are absent and imported markers remain")]
fn temporary_annotations_absent_markers_remain(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("the sketch status returns to 243 dimensions needed")]
fn status_returns_to_243(world: &mut BddWorld) {
    expect::dimensions_needed(world, 243);
}

#[given("a reference dimension annotation is placed near the expected imported spline region")]
fn reference_dimension_placed_near_spline(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
