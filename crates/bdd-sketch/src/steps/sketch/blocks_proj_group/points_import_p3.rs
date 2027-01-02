// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306).

use super::{ops, points_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{annotation, line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The middle of the L and the width of the view around it, in centimeters.
const L_CENTER: [f64; 2] = [0.5, 0.25];
const L_WIDTH: f64 = 4.0;

#[when("the user open Points Import and its Options dialog")]
fn open_points_import_and_options(world: &mut BddWorld) {
    points_tool::open_chooser(world);
    points_tool::open_options(world);
}

#[then("Create points is selected in the captured state")]
fn create_points_selected_captured(world: &mut BddWorld) {
    points_tool::form_is(world, points_tool::POINTS);
}

#[when("the user cancel Options")]
fn user_cancels_options(world: &mut BddWorld) {
    points_tool::leave_options(world, "Cancel");
}

#[then("the parent Open dialog remains")]
fn parent_open_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[points_tool::OPTIONS], false);
    expect::panel_open(world, &[points_tool::CHOOSER], true);
}

#[when("the user cancel Open")]
fn user_cancels_open(world: &mut BddWorld) {
    points_tool::cancel_file(world);
}

#[then("the sketch returns to Ready without importing a workbook")]
fn returns_ready_without_importing(world: &mut BddWorld) {
    points_tool::closed_without_message(world);
    trace::is_unchanged(world);
}

#[given("the user imports that workbook with Create points in this session")]
fn import_that_workbook_create_points(world: &mut BddWorld) {
    points_tool::import(world, points_tool::POINTS);
}

#[given("the three imported markers from the retained two-column workbook are visible")]
fn three_imported_markers_visible(world: &mut BddWorld) {
    points_tool::came_in(world, points_tool::POINTS);
}

/// Place the distance of two rows of the workbook, and keep its editor open. Both rows are on a line
/// along an axis of the view, thus their distance is the level or the upright one.
fn place_size(world: &mut BddWorld, rows: [usize; 2]) {
    pick::look_at_area(world, L_CENTER, L_WIDTH);
    annotation::note_shape(world);
    line_tool::select(world, &rows.map(|row| Target::At(points_tool::PLACES[row])));
    annotation::place_text(world);
}

#[when("the user dimension the recorded origin-position and upper reference pair vertically")]
fn dimension_origin_and_upper_vertically(world: &mut BddWorld) {
    place_size(world, [0, 1]);
}

#[then("d74 initially selects 10.0000000 mm")]
fn d74_initially_selects_10(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d74", "10.0000000 mm");
}

#[when("the user accept unchanged and dimension the upper and left Point candidates horizontally")]
fn accept_d74_and_dimension_d75(world: &mut BddWorld) {
    line_tool::accept(world);
    place_size(world, [1, 2]);
}

#[then("d75 initially selects 5.0000000 mm")]
fn d75_initially_selects_5(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d75", "5.0000000 mm");
}

#[when("the user accept unchanged and exit General Dimension")]
fn accept_d75_and_exit_dimension(world: &mut BddWorld) {
    line_tool::accept(world);
    expect::status(world, &["Ready"]);
}

#[then("the sketch displays the 10 and 5 verification annotations")]
fn sketch_displays_10_and_5_annotations(world: &mut BddWorld) {
    annotation::shown(world, &["10", "5"]);
}

#[when("the user perform the four recorded Undo commands")]
fn perform_four_recorded_undo_commands(world: &mut BddWorld) {
    for _ in 0..4 {
        ops::undo(world);
    }
}

#[then("both temporary annotations are absent and imported markers remain")]
fn temporary_annotations_absent_markers_remain(world: &mut BddWorld) {
    annotation::absent(world, "10");
    annotation::absent(world, "5");
    points_tool::came_in(world, points_tool::POINTS);
}

#[then("the sketch status returns to 243 dimensions needed")]
fn status_returns_to_243(world: &mut BddWorld) {
    expect::dimensions_needed(world, 243);
}

#[given("a reference dimension annotation is placed near the expected imported spline region")]
fn reference_dimension_placed_near_spline(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
