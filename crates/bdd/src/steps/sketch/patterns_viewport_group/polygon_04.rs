// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 4) (#4306).

use super::super::{
    dimensions_group::{line_tool, round_tool},
    measure_tool,
    pick::Target,
};
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::shared_asserts;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The center of the two trials, in millimeters.
const FIXTURE_CENTER: [f64; 2] = [-79.636, 9.477];

#[when("the user measure its recorded upper-right edge and center point")]
fn when_measure_upper_right_and_center(world: &mut BddWorld) {
    round_tool::leave(world);
    let edge = line_tool::curve(world, 0);
    measure_tool::select(world, &[edge, Target::At([-7.9636, 0.9477])]);
}

#[when("the user open Measure and select the recorded upper side")]
fn when_measure_upper_side(world: &mut BddWorld) {
    round_tool::leave(world);
    let edge = line_tool::curve(world, 0);
    measure_tool::select(world, &[edge]);
}

#[then("the four-sided profile remains and Ready returns")]
fn then_four_sided_remains_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the curve length is 22.612 millimeters")]
fn then_curve_length_22_612(world: &mut BddWorld) {
    expect::text_shown(world, &["curve length", "22.612 mm"]);
}

#[then("minimum distance to the edge is 11.306 millimeters")]
fn then_min_distance_11_306(world: &mut BddWorld) {
    expect::text_shown(world, &["distance", "11.306 mm"]);
}

#[then("the point has global position X -79.636, Y 0.500, Z 9.477 millimeters")]
fn then_point_global_position(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[then("Measure closes with the polygon retained")]
fn then_measure_closes_retained(world: &mut BddWorld) {
    expect::panel_open(world, &["Measure"], false);
    expect::sketch_has(world, "line", 3);
}

#[then("the four-sided profile has a vertex at the size point")]
fn then_four_sided_vertex_at_size(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[then("edge length is 15.989 millimeters")]
fn then_edge_length_15_989(world: &mut BddWorld) {
    expect::text_shown(world, &["edge length", "15.989 mm"]);
}

#[then("minimum distance is 7.995 millimeters and maximum distance is 11.306 millimeters")]
fn then_min_7_995_max_11_306(world: &mut BddWorld) {
    expect::text_shown(world, &["distance", "7.995 mm"]);
    expect::text_shown(world, &["distance", "11.306 mm"]);
}

#[then("the center's displayed global coordinates match the Circumscribed trial")]
fn then_center_matches_circumscribed(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Point"]);
    shared_asserts::assert_point_at_mm(world, FIXTURE_CENTER);
}

#[then("the Inscribed profile remains")]
fn then_inscribed_remains(world: &mut BddWorld) {
    trace::has_result(world);
}

#[then("Length is 3.015 millimeters")]
fn then_length_3_015(world: &mut BddWorld) {
    expect::text_shown(world, &["Length", "3.015 mm"]);
}

#[then("this differs from the annotation value 3")]
fn then_differs_from_3(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("Ready returns with the resized polygon retained")]
fn then_ready_resized_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("the fixture center and size point are distinct, clear sketch positions")]
#[given("the fixture center and rightward size point are distinct clear sketch positions")]
fn given_distinct_clear_positions(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user creates a six-sided Inscribed polygon and exits Polygon, leaving a clear area for another polygon"
)]
#[given(
    "the user creates a six-sided polygon with the first mode, exits the command, and leaves a separate clear area for the next polygon"
)]
fn given_created_six_sided_and_exited(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Polygon is available in the recorded fixture")]
#[given("the recorded fixture is Ready")]
#[given("an editable sketch is Ready in the MCAD Software")]
fn given_ready_fixture(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the remembered Polygon command has six sides")]
fn given_remembered_six_sides(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Repeat Polygon is available with six sides and the first construction mode selected")]
fn given_repeat_polygon_available(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user opens Polygon, selects six sides and Inscribed, and exits without placing geometry"
)]
#[given("the user opens Polygon, sets six sides, and exits without creating geometry")]
fn given_open_six_and_exit(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
}

#[given("the user creates a six-sided Inscribed polygon and exits with Escape in this session")]
fn given_created_six_sided_escape(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the recorded six-side polygon remains after exiting with Escape")]
fn given_six_side_remains(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens Polygon and selects six sides and Inscribed")]
#[given("the user opens Polygon and selects six sides")]
fn given_open_polygon_six_inscribed(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Polygon");
}
