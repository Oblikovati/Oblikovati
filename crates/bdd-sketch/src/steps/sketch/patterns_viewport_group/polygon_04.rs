// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 4) (#4306).

use super::{ops, polygon_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{annotation, line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::{measure_tool, panel_checks, shared_asserts, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user measure its recorded upper-right edge and center point")]
fn when_measure_upper_right_and_center(world: &mut BddWorld) {
    round_tool::leave(world);
    let [center, size] = polygon_tool::places(world);
    let reach = size[0] - center[0];
    // The upper right side goes from the corner at the right to the corner at the top.
    let on_edge = [center[0] + reach * 0.75, center[1] + reach * 0.25];
    measure_tool::select(world, &[Target::At(on_edge), Target::At(center)]);
}

#[when("the user open Measure and select the recorded upper side")]
fn when_measure_upper_side(world: &mut BddWorld) {
    round_tool::leave(world);
    let edge = line_tool::curve(world, polygon_tool::UPPER_SIDE);
    measure_tool::select(world, &[edge]);
}

#[then("the four-sided profile remains and Ready returns")]
fn then_four_sided_remains_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::has_new(world, "line", 4);
}

#[then("the curve length is 22.612 millimeters")]
fn then_curve_length_22_612(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 22.612 mm"]);
}

#[then("minimum distance to the edge is 11.306 millimeters")]
fn then_min_distance_11_306(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 11.306 mm"]);
}

#[then("the point has global position X -79.636, Y 0.500, Z 9.477 millimeters")]
fn then_point_global_position(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["-79.636, 0.500, 9.477"]);
}

#[then("Measure closes with the polygon retained")]
fn then_measure_closes_retained(world: &mut BddWorld) {
    expect::panel_open(world, &["Measure"], false);
    expect::sketch_has(world, "line", 4);
}

#[then("the four-sided profile has a vertex at the size point")]
fn then_four_sided_vertex_at_size(world: &mut BddWorld) {
    trace::has_new(world, "line", 4);
    let size = polygon_tool::places(world)[1];
    let rows = shared_asserts::active_sketch_entities(world);
    let nearest = rows
        .iter()
        .flat_map(shared_asserts::entity_points_cm)
        .map(|at| shared_asserts::distance(at, size))
        .fold(f64::INFINITY, f64::min);
    assert!(
        nearest <= polygon_tool::CLICK_CM,
        "size point {size:?} cm: expected a vertex there, got one at {nearest} cm from it"
    );
}

#[then("edge length is 15.989 millimeters")]
fn then_edge_length_15_989(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 15.989 mm"]);
}

#[then("minimum distance is 7.995 millimeters and maximum distance is 11.306 millimeters")]
fn then_min_7_995_max_11_306(world: &mut BddWorld) {
    let rows = ["Minimum Distance 7.995 mm", "Maximum Distance 11.306 mm"];
    measure_tool::reports(world, &rows);
}

#[then("the center's displayed global coordinates match the Circumscribed trial")]
fn then_center_matches_circumscribed(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["-79.636, 0.500, 9.477"]);
}

#[then("the Inscribed profile remains")]
fn then_inscribed_remains(world: &mut BddWorld) {
    trace::has_result(world);
}

#[then("Length is 3.015 millimeters")]
fn then_length_3_015(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 3.015 mm"]);
}

#[then("this differs from the annotation value 3")]
fn then_differs_from_3(world: &mut BddWorld) {
    annotation::shown(world, &["3"]);
    measure_tool::reports(world, &["Length 3.015 mm"]);
}

#[then("Ready returns with the resized polygon retained")]
fn then_ready_resized_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::sketch_has(world, "line", 6);
}

#[given("the fixture center and size point are distinct, clear sketch positions")]
#[given("the fixture center and rightward size point are distinct clear sketch positions")]
fn given_distinct_clear_positions(world: &mut BddWorld) {
    polygon_tool::show_clear_places(world);
}

#[given(
    "the user creates a six-sided Inscribed polygon and exits Polygon, leaving a clear area for another polygon"
)]
#[given(
    "the user creates a six-sided polygon with the first mode, exits the command, and leaves a separate clear area for the next polygon"
)]
fn given_created_six_sided_and_exited(world: &mut BddWorld) {
    polygon_tool::draw_earlier(world, polygon_tool::SIX_INSCRIBED);
}

#[given("Polygon is available in the recorded fixture")]
#[given("the recorded fixture is Ready")]
#[given("an editable sketch is Ready in the MCAD Software")]
fn given_ready_fixture(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("the remembered Polygon command has six sides")]
fn given_remembered_six_sides(world: &mut BddWorld) {
    polygon_tool::open(world);
    panel_checks::number_is(world, "Sides", 6.0);
    round_tool::leave(world);
}

#[given("Repeat Polygon is available with six sides and the first construction mode selected")]
fn given_repeat_polygon_available(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
    expect::text_shown(world, &["Repeat Polygon"]);
    ops::tap_key(world, "Escape");
    expect::menu_open(world, false);
}

#[given(
    "the user opens Polygon, selects six sides and Inscribed, and exits without placing geometry"
)]
#[given("the user opens Polygon, sets six sides, and exits without creating geometry")]
fn given_open_six_and_exit(world: &mut BddWorld) {
    polygon_tool::open(world);
    polygon_tool::set_shape(world, polygon_tool::SIX_INSCRIBED);
    round_tool::leave(world);
    trace::is_unchanged(world);
}

#[given("the user creates a six-sided Inscribed polygon and exits with Escape in this session")]
fn given_created_six_sided_escape(world: &mut BddWorld) {
    polygon_tool::draw(world, polygon_tool::SIX_INSCRIBED);
}

#[given("the recorded six-side polygon remains after exiting with Escape")]
fn given_six_side_remains(world: &mut BddWorld) {
    trace::has_new(world, "line", 6);
    expect::status(world, &["Ready"]);
}

#[given("the user opens Polygon and selects six sides and Inscribed")]
#[given("the user opens Polygon and selects six sides")]
fn given_open_polygon_six_inscribed(world: &mut BddWorld) {
    polygon_tool::open(world);
    polygon_tool::set_shape(world, polygon_tool::SIX_INSCRIBED);
}
