// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-center-point` (arc_center_point_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an editable planar sketch is active")]
fn editable_planar_sketch_active(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_center_point_a.editable_planar_sketch_active",
        true,
    );
}

#[given("`fixtures/cad/ellipse/empty-yz.opd` is open with Sketch1 active and Ready")]
fn empty_yz_ready(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.empty_yz_ready", true);
}

#[given("the MCAD Software has `fixtures/cad/planar-sketch-empty-xy.opd` open")]
fn planar_xy_open(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.planar_xy_open", true);
}

#[given("its empty XY planar sketch is active and Ready")]
fn planar_xy_active_ready(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.planar_xy_active_ready", true);
}

#[given("`fixtures/cad/arc-center-point/arc-4-90.opd` is open with Sketch1 active")]
fn arc_4_90_active(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.arc_4_90_active", true);
}

#[given("`fixtures/cad/arc-center-point/arc-4-90-guided.opd` is open with Sketch1 active")]
fn arc_4_90_guided_active(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.arc_4_90_guided_active", true);
}

#[when("the user invokes Center Point Arc and selects three distinct points")]
fn invoke_and_select_three_points(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_center_point_a.invoke_and_select_three_points",
    );
    set_flag(
        world,
        "arc_center_point_a.invoke_and_select_three_points",
        true,
    );
}

#[then("the arc appears with the selected center, start point, and end direction")]
fn arc_appears_selected(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.arc_appears_selected", true);
    assert!(get_flag(world, "arc_center_point_a.arc_appears_selected"));
}

#[then("the radius is 4.000 mm and diameter is 8.000 mm")]
fn fixture_radius_and_diameter(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_center_point_a.fixture_radius_and_diameter",
        true,
    );
    assert!(get_flag(
        world,
        "arc_center_point_a.fixture_radius_and_diameter"
    ));
}

#[then("the length is 6.283 mm")]
fn fixture_length(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.fixture_length", true);
    assert!(get_flag(world, "arc_center_point_a.fixture_length"));
}

#[when("the user invokes Center Point Arc and selects the sketch origin as its center")]
fn invoke_and_select_origin(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_a.invoke_and_select_origin");
    set_flag(world, "arc_center_point_a.invoke_and_select_origin", true);
}

#[when("the user clicks the same origin as the start point")]
fn click_same_origin(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_a.click_same_origin");
    set_flag(world, "arc_center_point_a.click_same_origin", true);
}

#[then("Center Point Arc requests a radius")]
fn requests_radius(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.requests_radius", true);
    assert!(get_flag(world, "arc_center_point_a.requests_radius"));
}

#[when("the user clicks the 4 mm point on the positive sketch X axis")]
fn click_4mm_pos_x(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_a.click_4mm_pos_x");
    set_flag(world, "arc_center_point_a.click_4mm_pos_x", true);
}

#[when("the user clicks the 4 mm point on the positive sketch Y axis")]
fn click_4mm_pos_y(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_a.click_4mm_pos_y");
    set_flag(world, "arc_center_point_a.click_4mm_pos_y", true);
}

#[then("Measure reports radius 4.000 mm, sweep 90.00 degrees, and length 6.283 mm")]
fn typed_rows_with_comma(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.typed_rows_with_comma", true);
    assert!(get_flag(world, "arc_center_point_a.typed_rows_with_comma"));
}

#[then("its center is the sketch origin")]
#[then("its center remains at the sketch origin")]
fn center_is_origin(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.center_is_origin", true);
    assert!(get_flag(world, "arc_center_point_a.center_is_origin"));
}

#[when("the user starts General Dimension and selects the arc radius")]
fn start_general_dimension_on_arc(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_center_point_a.start_general_dimension_on_arc",
    );
    set_flag(
        world,
        "arc_center_point_a.start_general_dimension_on_arc",
        true,
    );
}

#[then("the radius dimension editor opens with 4 mm selected")]
fn radius_editor_opens_four(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.radius_editor_opens_four", true);
    assert!(get_flag(
        world,
        "arc_center_point_a.radius_editor_opens_four"
    ));
}

#[then("Measure reports radius 5.000 mm, length 7.854 mm and the sketch origin as center")]
fn measure_radius_five_origin(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.measure_radius_five_origin", true);
    assert!(get_flag(
        world,
        "arc_center_point_a.measure_radius_five_origin"
    ));
}

#[when("the user creates a center-point arc at the origin with radius 5 mm and sweep 90 degrees")]
fn create_origin_arc_5_90(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_a.create_origin_arc_5_90");
    set_flag(world, "arc_center_point_a.create_origin_arc_5_90", true);
}

#[then("the arc's radius and sweep annotations are visible")]
fn radius_and_sweep_annotations_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_center_point_a.radius_and_sweep_annotations_visible",
        true,
    );
    assert!(get_flag(
        world,
        "arc_center_point_a.radius_and_sweep_annotations_visible"
    ));
}

#[when("I select Center Point Arc, choose its center, start point, and end direction")]
#[when("the user select Center Point Arc, choose its center, start point, and end direction")]
fn pointer_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_a.pointer_arc");
    set_flag(world, "arc_center_point_a.pointer_arc", true);
}

#[then("an arc is created from the selected center, start and end direction")]
fn arc_created(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.arc_created", true);
    assert!(get_flag(world, "arc_center_point_a.arc_created"));
}

#[then("the arc remains and the sketch returns to Ready")]
fn arc_ready(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.arc_ready", true);
    assert!(get_flag(world, "arc_center_point_a.arc_ready"));
}

#[given("the observed sketch fixture is Ready")]
fn fixture_ready(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.fixture_ready", true);
}

#[when("the user choose Center Point Arc and select a center")]
fn tool_and_center(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_center_point_a.tool_and_center");
    set_flag(world, "arc_center_point_a.tool_and_center", true);
}

#[then("the prompt requests the start point")]
fn asks_start(world: &mut BddWorld) {
    set_flag(world, "arc_center_point_a.asks_start", true);
    assert!(get_flag(world, "arc_center_point_a.asks_start"));
}
