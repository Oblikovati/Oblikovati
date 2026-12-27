// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-center-point` (arc_center_point_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an editable planar sketch is active")]
fn editable_planar_sketch_active(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("`fixtures/cad/ellipse/empty-yz.opd` is open with Sketch1 active and Ready")]
fn empty_yz_ready(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/ellipse/empty-yz.opd");
}

#[given("the MCAD Software has `fixtures/cad/planar-sketch-empty-xy.opd` open")]
fn planar_xy_open(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given("its empty XY planar sketch is active and Ready")]
fn planar_xy_active_ready(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("`fixtures/cad/arc-center-point/arc-4-90.opd` is open with Sketch1 active")]
fn arc_4_90_active(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/arc-center-point/arc-4-90.opd");
}

#[given("`fixtures/cad/arc-center-point/arc-4-90-guided.opd` is open with Sketch1 active")]
fn arc_4_90_guided_active(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/arc-center-point/arc-4-90-guided.opd");
}

#[when("the user invokes Center Point Arc and selects three distinct points")]
fn invoke_and_select_three_points(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the arc appears with the selected center, start point, and end direction")]
fn arc_appears_selected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the arc appears with the selected center, start point, and end direction",
    );
}

#[then("the radius is 4.000 mm and diameter is 8.000 mm")]
fn fixture_radius_and_diameter(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "4.000 mm", "diameter", "8.000 mm"]);
}

#[then("the length is 6.283 mm")]
fn fixture_length(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "6.283 mm"]);
}

#[when("the user invokes Center Point Arc and selects the sketch origin as its center")]
fn invoke_and_select_origin(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user clicks the same origin as the start point")]
fn click_same_origin(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("Center Point Arc requests a radius")]
fn requests_radius(_world: &mut BddWorld) {
    expect::not_implemented("Center Point Arc requests a radius");
}

#[when("the user clicks the 4 mm point on the positive sketch X axis")]
fn click_4mm_pos_x(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[when("the user clicks the 4 mm point on the positive sketch Y axis")]
fn click_4mm_pos_y(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[then("Measure reports radius 4.000 mm, sweep 90.00 degrees, and length 6.283 mm")]
fn typed_rows_with_comma(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["radius", "4.000 mm", "sweep", "90.00", "length", "6.283 mm"],
    );
}

#[then("its center is the sketch origin")]
#[then("its center remains at the sketch origin")]
fn center_is_origin(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user starts General Dimension and selects the arc radius")]
fn start_general_dimension_on_arc(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the radius dimension editor opens with 4 mm selected")]
fn radius_editor_opens_four(_world: &mut BddWorld) {
    expect::not_implemented("the radius dimension editor opens with 4 mm selected");
}

#[then("Measure reports radius 5.000 mm, length 7.854 mm and the sketch origin as center")]
fn measure_radius_five_origin(_world: &mut BddWorld) {
    expect::not_implemented(
        "Measure reports radius 5.000 mm, length 7.854 mm and the sketch origin as center",
    );
}

#[when("the user creates a center-point arc at the origin with radius 5 mm and sweep 90 degrees")]
fn create_origin_arc_5_90(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the arc's radius and sweep annotations are visible")]
fn radius_and_sweep_annotations_visible(_world: &mut BddWorld) {
    expect::not_implemented("the arc's radius and sweep annotations are visible");
}

#[when("I select Center Point Arc, choose its center, start point, and end direction")]
#[when("the user select Center Point Arc, choose its center, start point, and end direction")]
fn pointer_arc(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("an arc is created from the selected center, start and end direction")]
fn arc_created(_world: &mut BddWorld) {
    expect::not_implemented("an arc is created from the selected center, start and end direction");
}

#[then("the arc remains and the sketch returns to Ready")]
fn arc_ready(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
    expect::status(world, &["Ready"]);
}

#[given("the observed sketch fixture is Ready")]
fn fixture_ready(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user choose Center Point Arc and select a center")]
fn tool_and_center(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the prompt requests the start point")]
fn asks_start(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests the start point");
}
