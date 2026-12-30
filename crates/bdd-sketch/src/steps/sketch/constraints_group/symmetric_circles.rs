// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `symmetric` (symmetric_circles) Cucumber steps (#4306).

use super::relation_flow::{self, Slope};
use super::symmetric_tool::{self, MARKS, SYMMETRIC};
use super::{common, relation_tool};
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::{measure_tool, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The scenario state has the rows of the last measurements under this name.
const MEASURED: &str = "measured_rows";

/// The first `count` circles have the color of the selection.
fn circles_are_selected(world: &mut BddWorld, count: usize) {
    for circle in common::circle_pair(world).into_iter().take(count) {
        pick::target_has_selection_color(world, circle, true);
    }
}

/// The command has both circles and asks for one more item, which is the axis.
fn asks_for_axis(world: &mut BddWorld) {
    relation_tool::asks_second(world);
    circles_are_selected(world, 2);
}

fn centers_are_mirrored(world: &BddWorld) {
    let centers = relation_tool::circle_centers(world);
    symmetric_tool::are_mirrored(world, [centers[0], centers[1]], 0);
}

/// `count` rows of the last measurements contain `part`.
fn measured_has(world: &BddWorld, part: &str, count: usize) {
    let rows = world.sketch.kv.get(MEASURED);
    let rows = rows.expect("Measure: expected an earlier step that measures centers and ends");
    let rows: Vec<String> = serde_json::from_str(rows).expect("rows as JSON");
    let found = rows.iter().filter(|row| row.contains(part)).count();
    assert_eq!(found, count, "Measure: rows with {part:?} in {rows:?}");
}

#[given("the user applies Equal to the two circles")]
#[given("the user applies Equal to the circles")]
fn given_equal_circles(world: &mut BddWorld) {
    let circles = common::circle_pair(world);
    relation_flow::relate_and_leave(world, "Equal", &circles);
}

#[given("the two circles have an Equal relation")]
#[given("the two 12 mm diameter circles have an Equal relation")]
fn given_circles_have_equal(world: &mut BddWorld) {
    relation_flow::has(world, "Equal", 1);
}

#[when("the user invokes the tooltip-identified Symmetric command and select the first circle")]
fn invoke_symmetric_select_first_circle(world: &mut BddWorld) {
    let [first, _] = common::circle_pair(world);
    relation_tool::select(world, SYMMETRIC, &[first]);
}

#[then("the prompt requests the second sketch element")]
fn prompt_requests_second_element(world: &mut BddWorld) {
    relation_tool::asks_second(world);
    circles_are_selected(world, 1);
}

#[then("the sketch returns to Ready without visible circle movement")]
fn ready_without_circle_movement(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, SYMMETRIC, 0);
}

#[when("the user invokes Symmetric again and select the first circle then the second circle")]
fn invoke_symmetric_select_both_circles(world: &mut BddWorld) {
    let circles = common::circle_pair(world);
    relation_tool::select(world, SYMMETRIC, &circles);
}

#[then("the prompt requests a symmetry line")]
fn prompt_requests_symmetry_line(world: &mut BddWorld) {
    asks_for_axis(world);
}

#[when("the user presses Escape before selecting an axis")]
fn escape_before_axis(world: &mut BddWorld) {
    round_tool::leave(world);
}

#[then("both circles retain their previous visible positions")]
fn both_circles_retain_positions(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, SYMMETRIC, 0);
}

#[when("the user invokes Symmetric and select the left circle then the right circle")]
fn invoke_symmetric_left_then_right_circle(world: &mut BddWorld) {
    invoke_symmetric_select_both_circles(world);
    asks_for_axis(world);
}

#[when("the user selects a separate rectangle's vertical edge as the symmetry line")]
fn select_rectangle_vertical_edge(world: &mut BddWorld) {
    relation_flow::line_is(world, 0, Slope::Upright);
    let edge = line_tool::curve(world, 0);
    pick::click(world, edge);
}

#[then("the first circle moves to the opposite side of that line")]
fn first_circle_moves_opposite_side(world: &mut BddWorld) {
    trace::has_moved(world, 1);
    centers_are_mirrored(world);
}

#[then("symmetry glyphs appear and the command requests the first sketch element again")]
fn glyphs_appear_and_first_element(world: &mut BddWorld) {
    relation_flow::has(world, SYMMETRIC, 1);
    relation_flow::marks_are(world, SYMMETRIC, MARKS);
    relation_tool::asks_first(world);
}

#[then("both diameters are 12.000 mm")]
fn both_diameters_12(world: &mut BddWorld) {
    measure_tool::reports_times(world, "Diameter 12.000 mm", 2);
}

#[then("center distance is 54.923 mm at displayed precision")]
fn center_distance_54_923(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Center Distance 54.923 mm"]);
}

#[then("minimum and maximum distances are 42.923 mm and 66.923 mm")]
fn min_max_42_923_and_66_923(world: &mut BddWorld) {
    measure_tool::reports_parts(
        world,
        &["Minimum Distance 42.923 mm", "Maximum Distance 66.923 mm"],
    );
}

#[when("the user measures each circle center and both endpoints of the selected symmetry axis")]
fn measure_circle_centers_and_axis_endpoints(world: &mut BddWorld) {
    let centers = relation_tool::circle_centers(world);
    let ends = line_tool::ends(world, 0);
    let mut found = Vec::new();
    for pair in [[centers[0], centers[1]], ends] {
        measure_tool::select(world, &pair.map(Target::At));
        found.extend(measure_tool::rows(world));
    }
    let found = serde_json::to_string(&found).expect("rows as JSON");
    world.sketch.kv.insert(MEASURED.into(), found);
}

#[then("the circle centers share global X 0.000 mm and Y -7.023 mm")]
fn circle_centers_share_x_y(world: &mut BddWorld) {
    measured_has(world, "0.000, -7.023, ", 2);
}

#[then("their global Z coordinates are -12.949 mm and -67.873 mm")]
fn circle_centers_z(world: &mut BddWorld) {
    measured_has(world, "0.000, -7.023, -12.949", 1);
    measured_has(world, "0.000, -7.023, -67.873", 1);
}

#[then("both axis endpoints have global X 0.000 mm and Z -40.411 mm")]
fn axis_endpoints_x_z(world: &mut BddWorld) {
    measured_has(world, ", -40.411)", 2);
}

#[then("the displayed circle-center midpoint lies on the supporting symmetry line")]
fn circle_center_midpoint_on_axis(world: &mut BddWorld) {
    centers_are_mirrored(world);
}

#[then("the circles return to their prior visible positions")]
fn circles_return_to_prior_positions(world: &mut BddWorld) {
    trace::is_reverted(world);
    relation_flow::has(world, SYMMETRIC, 0);
}

#[then("the symmetric circle placement returns")]
fn symmetric_circle_placement_returns(world: &mut BddWorld) {
    trace::came_back(world);
    relation_flow::has(world, SYMMETRIC, 1);
    centers_are_mirrored(world);
}

#[given(
    "the user applies Symmetric to the first circle, second circle and separate axis, then exits the command"
)]
fn given_apply_symmetric_circles_exit(world: &mut BddWorld) {
    let [first, second] = common::circle_pair(world);
    let axis = line_tool::curve(world, 0);
    relation_flow::relate_and_leave(world, SYMMETRIC, &[first, second, axis]);
}

#[given("the circle pair retains symmetry about that axis")]
fn given_circles_retain_symmetry(world: &mut BddWorld) {
    relation_flow::has(world, SYMMETRIC, 1);
    centers_are_mirrored(world);
}

#[when("the user invokes Symmetric and select the reflected first circle then the right circle")]
fn invoke_symmetric_reflected_circles(world: &mut BddWorld) {
    trace::note_start(world);
    invoke_symmetric_select_both_circles(world);
}

#[when("the settled prompt requests a symmetry line")]
fn settled_prompt_requests_symmetry_line(world: &mut BddWorld) {
    asks_for_axis(world);
}

#[when("the user selects the same symmetry line")]
fn select_same_symmetry_line(world: &mut BddWorld) {
    let axis = line_tool::curve(world, 0);
    pick::click(world, axis);
}

#[then("the command requests the first sketch element")]
fn command_requests_first_sketch_element(world: &mut BddWorld) {
    relation_tool::asks_first(world);
}

#[then("Ready returns with the prior circle placement retained")]
fn ready_retains_prior_circle_placement(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, SYMMETRIC, 1);
    centers_are_mirrored(world);
}
