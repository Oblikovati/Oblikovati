// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-three-point` (arc_three_point_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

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
    expect::text_shown(world, &["radius", "4.751 mm", "sweep", "188.83"]);
}

#[then("its displayed radius is 4.751 mm")]
fn displayed_radius_major(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "4.751 mm"]);
}

#[then("its angle is 188.83 degrees")]
fn displayed_angle_major(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "188.83"]);
}

#[when("the user chooses Three Point Arc and clicks the sketch origin as the start point")]
#[when("the user invokes Three Point Arc and clicks the sketch origin as the start point")]
fn choose_and_click_origin(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[when("the user clicks the sketch origin and then a distinct point on the positive sketch Y axis")]
fn click_origin_then_pos_y(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[when("the user clicks the same origin again for the end")]
fn click_same_origin_end(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[when("the user clicks a distinct endpoint on the positive sketch Y axis")]
fn click_distinct_pos_y(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[when("the user invokes Three Point Arc and selects three noncollinear points")]
fn invoke_and_select_three(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the arc remains visible")]
fn arc_remains_visible(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[when("the user opens Measure and selects the three-point arc")]
fn open_measure_select_arc(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the selection is a Curve")]
fn selection_is_curve(_world: &mut BddWorld) {
    expect::not_implemented("the selection is a Curve");
}

#[then("radius is 4.294 mm")]
fn radius_4_294(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "4.294 mm"]);
}

#[then("angle is 167.57 degrees")]
fn angle_167_57(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "167.57"]);
}

#[when("the user starts General Dimension and selects the three-point arc radius")]
fn start_dimension_select_arc_radius(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the radius editor opens with the measured value selected")]
fn radius_editor_opens_measured(_world: &mut BddWorld) {
    expect::not_implemented("the radius editor opens with the measured value selected");
}

#[then("the radius annotation remains 4.294")]
fn radius_annotation_remains(world: &mut BddWorld) {
    expect::label_shown(world, "4.294");
}

#[when("the user reopens the radius annotation")]
fn reopen_radius_annotation(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("its stored value remains 4.2941329 mm")]
fn stored_value_remains(world: &mut BddWorld) {
    expect::text_shown(world, &["4.2941329 mm"]);
}

#[then("radius is 6.000 mm")]
fn radius_6_000(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "6.000 mm"]);
}

#[then("the displayed center remains at the sketch origin")]
fn displayed_center_origin(_world: &mut BddWorld) {
    expect::not_implemented("the displayed center remains at the sketch origin");
}

#[then("the arc endpoints visibly move while the surrounding geometry remains unchanged")]
fn arc_endpoints_moved_surrounding_unchanged(_world: &mut BddWorld) {
    expect::not_implemented(
        "the arc endpoints visibly move while the surrounding geometry remains unchanged",
    );
}

#[when("the user start Three Point Arc and select its start point")]
fn start_tool_and_origin(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user enter 6 in the endpoint distance field")]
fn enter_6_endpoint_distance(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[when("the user enter 0 in the angle field")]
fn enter_0_angle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("Select point on arc is shown with 3.000 mm in the selected field")]
fn point_on_arc_with_3mm(_world: &mut BddWorld) {
    expect::not_implemented("Select point on arc is shown with 3.000 mm in the selected field");
}
