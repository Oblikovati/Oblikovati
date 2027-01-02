// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `points-import` (#4306, #4430).

use super::{format_tool, ops, points_tool};
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("status changes from 243 to 249 dimensions needed")]
fn status_changes_to_249(world: &mut BddWorld) {
    expect::dimensions_needed(world, 249);
}

#[given(
    "`fixtures/cad/geometry-format/scenario-lines.lin` is available as a line type definition file"
)]
fn scenario_lines_lin_available(world: &mut BddWorld) {
    ops::stage_file(world, "fixtures/cad/geometry-format/scenario-lines.lin");
}

#[given(
    "the user loads BORDER from the definition file and sets the current format to BORDER, Blue and 3.99 mm with no geometry selected"
)]
fn load_border_and_set_creation_format(world: &mut BddWorld) {
    format_tool::set_creation_format(world, ["BORDER", "Blue", "3.99 mm"]);
}

#[given("Show Format is enabled")]
fn show_format_is_enabled(world: &mut BddWorld) {
    format_tool::formats_shown(world, true);
}

#[given(
    "the user imports the workbook with Create points, then imports it again with Create lines"
)]
fn import_points_then_lines(world: &mut BddWorld) {
    points_tool::import(world, points_tool::POINTS);
    points_tool::import(world, points_tool::LINES);
}

#[given("the user assigns Dashed and Red to the existing separate line and enables Show Format")]
fn assign_dashed_red_to_existing_line(world: &mut BddWorld) {
    format_tool::assign_to_line(world);
    format_tool::formats_shown(world, true);
}

#[given(
    "the existing line displays its assigned formatting and the sketch shows 249 dimensions needed"
)]
fn existing_line_displays_formatting_249(world: &mut BddWorld) {
    format_tool::line_has_format(world, true);
    expect::dimensions_needed(world, 249);
}

#[when("the user hide Show Format")]
#[when("the user hides Show Format")]
fn user_hides_show_format(world: &mut BddWorld) {
    format_tool::toggle(world);
    format_tool::formats_shown(world, false);
}

#[then("continuous default-format connecting segments are visible")]
fn default_format_connecting_segments_visible(world: &mut BddWorld) {
    points_tool::places_have(world, "line");
    points_tool::lines_have_format(world, false);
}

#[then(
    "the existing line uses its default-format display and the connecting segments remain visible"
)]
fn existing_line_default_display_and_connecting_visible(world: &mut BddWorld) {
    format_tool::line_has_format(world, false);
    points_tool::places_have(world, "line");
    points_tool::lines_are_drawn(world);
}

#[when("the user undoes once")]
fn user_undoes_once(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("assigned formatting returns and status remains 249")]
fn assigned_formatting_returns_status_249(world: &mut BddWorld) {
    format_tool::formats_shown(world, true);
    points_tool::lines_have_format(world, true);
    expect::dimensions_needed(world, 249);
}

#[then(
    "the existing line's assigned formatting returns and the sketch still shows 249 dimensions needed"
)]
fn existing_line_formatting_returns_249(world: &mut BddWorld) {
    format_tool::line_has_format(world, true);
    expect::dimensions_needed(world, 249);
}

#[then("the added connecting geometry disappears and status returns to 243")]
#[then(
    "the imported connecting geometry disappears and the sketch returns to 243 dimensions needed"
)]
fn connecting_geometry_disappears_status_243(world: &mut BddWorld) {
    trace::went_away(world);
    expect::dimensions_needed(world, 243);
}

#[then("the original imported point markers remain")]
#[then("the imported point markers remain")]
fn imported_point_markers_remain(world: &mut BddWorld) {
    points_tool::places_have(world, "point");
}

#[then("the connecting geometry returns and status displays 249")]
#[then("the connecting geometry returns and the sketch shows 249 dimensions needed")]
fn connecting_geometry_returns_249(world: &mut BddWorld) {
    trace::came_back(world);
    points_tool::places_have(world, "line");
    expect::dimensions_needed(world, 249);
}

#[given(
    "the user imports the workbook with Create points, then imports it again with Create lines, and opens Points again with the workbook selected"
)]
fn import_points_lines_reopen_with_workbook(world: &mut BddWorld) {
    points_tool::import(world, points_tool::POINTS);
    points_tool::import(world, points_tool::LINES);
    points_tool::open_chooser(world);
    points_tool::choose_workbook(world);
}

#[given("the recorded sketch retains earlier point and line imports at status 249")]
fn sketch_retains_point_and_line_imports_249(world: &mut BddWorld) {
    expect::dimensions_needed(world, 249);
}
