// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_a) Cucumber steps (#4306).

use super::super::dimensions_group::annotation;
use super::super::dimensions_group::round_tool;
use super::super::measure_tool;
use super::super::pick::Target;
use super::arc_draw;
use super::arc_draw::Side;
use super::common;
use super::rect_tool;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The editor shows the measured radius with seven decimals.
const MEASURED: &str = "4.2941329 mm";

#[given("`fixtures/cad/arc-three-point/major.opd` is open with Sketch1 active")]
fn major_arc_active(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/arc-three-point/major.opd");
}

#[given("`fixtures/cad/arc-three-point/minor-kit.opd` is open with Sketch1 active")]
fn minor_kit_active(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/arc-three-point/minor-kit.opd");
}

#[given("`fixtures/cad/arc-three-point/minor-guided.opd` is open with Sketch1 active")]
fn minor_guided_active(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/arc-three-point/minor-guided.opd");
}

#[then("radius is 4.751 mm and sweep 188.83 degrees")]
fn major_radius_and_sweep(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 4.751 mm", "Angle 188.83 deg"]);
}

#[then("its displayed radius is 4.751 mm")]
fn displayed_radius_major(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 4.751 mm"]);
}

#[then("its angle is 188.83 degrees")]
fn displayed_angle_major(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 188.83 deg"]);
}

#[when("the user chooses Three Point Arc and clicks the sketch origin as the start point")]
#[when("the user invokes Three Point Arc and clicks the sketch origin as the start point")]
fn choose_and_click_origin(world: &mut BddWorld) {
    arc_draw::start_at_origin(world);
}

#[when("the user clicks the sketch origin and then a distinct point on the positive sketch Y axis")]
fn click_origin_then_pos_y(world: &mut BddWorld) {
    arc_draw::click_origin(world);
    arc_draw::click_on_axis(world);
}

#[when("the user clicks the same origin again for the end")]
fn click_same_origin_end(world: &mut BddWorld) {
    arc_draw::click_origin(world);
}

#[when("the user clicks a distinct endpoint on the positive sketch Y axis")]
fn click_distinct_pos_y(world: &mut BddWorld) {
    arc_draw::click_on_axis(world);
}

#[when("the user invokes Three Point Arc and selects three noncollinear points")]
fn invoke_and_select_three(world: &mut BddWorld) {
    arc_draw::pick_column(world);
    arc_draw::click_beside(world, Side::Left);
}

#[then("the arc remains visible")]
fn arc_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[when("the user opens Measure and selects the three-point arc")]
fn open_measure_select_arc(world: &mut BddWorld) {
    measure_tool::select(world, &[Target::ArcNearStart]);
}

#[then("the selection is a Curve")]
fn selection_is_curve(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve"]);
}

#[then("radius is 4.294 mm")]
fn radius_4_294(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 4.294 mm"]);
}

#[then("angle is 167.57 degrees")]
fn angle_167_57(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 167.57 deg"]);
}

#[when("the user starts General Dimension and selects the three-point arc radius")]
fn start_dimension_select_arc_radius(world: &mut BddWorld) {
    arc_draw::note_arc(world);
    round_tool::place_size(world, Target::ArcNearStart, "Radius");
}

#[then("the radius editor opens with the measured value selected")]
fn radius_editor_opens_measured(world: &mut BddWorld) {
    expect::field_value(world, "Value", MEASURED);
}

#[then("the radius annotation remains 4.294")]
fn radius_annotation_remains(world: &mut BddWorld) {
    annotation::shown(world, &["4.294"]);
}

#[when("the user reopens the radius annotation")]
fn reopen_radius_annotation(world: &mut BddWorld) {
    round_tool::leave(world);
    round_tool::reopen(world, "4.294");
}

#[then("its stored value remains 4.2941329 mm")]
fn stored_value_remains(world: &mut BddWorld) {
    expect::field_value(world, "Value", MEASURED);
}

#[then("radius is 6.000 mm")]
fn radius_6_000(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 6.000 mm"]);
}

#[then("the displayed center remains at the sketch origin")]
fn displayed_center_origin(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Point (0.000, 0.000, 0.000) mm"]);
}

#[then("the arc endpoints visibly move while the surrounding geometry remains unchanged")]
fn arc_endpoints_moved_surrounding_unchanged(world: &mut BddWorld) {
    arc_draw::only_arc_ends_moved(world);
}

#[when("the user start Three Point Arc and select its start point")]
fn start_tool_and_origin(world: &mut BddWorld) {
    arc_draw::start_at_origin(world);
}

#[when("the user enter 6 in the endpoint distance field")]
fn enter_6_endpoint_distance(world: &mut BddWorld) {
    rect_tool::keys(world, &["6"]);
}

#[when("the user enter 0 in the angle field")]
fn enter_0_angle(world: &mut BddWorld) {
    rect_tool::locked_then(world, ("Length", "6 mm"), "Angle");
    rect_tool::keys(world, &["0"]);
}

#[then("Select point on arc is shown with 3.000 mm in the selected field")]
fn point_on_arc_with_3mm(world: &mut BddWorld) {
    arc_draw::asks_for_point(world);
    expect::field_value(world, "Radius", "3.000 mm");
}
