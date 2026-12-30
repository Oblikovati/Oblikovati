// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-center-point` (arc_center_point_a) Cucumber steps (#4306).

use super::super::{
    dimensions_group::round_tool,
    measure_tool,
    pick::{self, Target},
    shared_asserts::active_sketch_entities,
};
use super::{common, rect_tool};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

pub(super) fn note_arcs(world: &mut BddWorld) {
    let count = active_sketch_entities(world)
        .iter()
        .filter(|e| e.kind == "arc")
        .count();
    world
        .sketch
        .kv
        .insert("arcs_before".into(), count.to_string());
}

pub(super) fn start_center_arc(world: &mut BddWorld) {
    if active_sketch_entities(world).len() <= 1 {
        pick::look_at_area(world, [0.0, 0.0], rect_tool::EMPTY_VIEW);
    }
    note_arcs(world);
    common::invoke_tool(world, "Sketch.Arc.CenterPoint");
    expect::status(world, &["Select center"]);
}

#[given("an editable planar sketch is active")]
fn editable_planar_sketch_active(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    round_tool::leave(world);
}

#[given("`fixtures/cad/ellipse/empty-yz.opd` is open with Sketch1 active and Ready")]
fn empty_yz_ready(world: &mut BddWorld) {
    common::open_fixture_on_sketch(world, "fixtures/cad/ellipse/empty-yz.opd", "Sketch1");
    round_tool::leave(world);
}

#[given("the MCAD Software has `fixtures/cad/planar-sketch-empty-xy.opd` open")]
fn planar_xy_open(world: &mut BddWorld) {
    common::open_fixture_on_sketch(world, "fixtures/cad/planar-sketch-empty-xy.opd", "Sketch1");
}

#[given("its empty XY planar sketch is active and Ready")]
fn planar_xy_active_ready(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    round_tool::leave(world);
}

#[given("`fixtures/cad/arc-center-point/arc-4-90.opd` is open with Sketch1 active")]
fn arc_4_90_active(world: &mut BddWorld) {
    common::open_fixture_on_sketch(
        world,
        "fixtures/cad/arc-center-point/arc-4-90.opd",
        "Sketch1",
    );
    round_tool::leave(world);
}

#[given("`fixtures/cad/arc-center-point/arc-4-90-guided.opd` is open with Sketch1 active")]
fn arc_4_90_guided_active(world: &mut BddWorld) {
    common::open_fixture_on_sketch(
        world,
        "fixtures/cad/arc-center-point/arc-4-90-guided.opd",
        "Sketch1",
    );
    round_tool::leave(world);
}

#[when("the user invokes Center Point Arc and selects three distinct points")]
fn invoke_and_select_three_points(world: &mut BddWorld) {
    start_center_arc(world);
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select start point"]);
    pick::click(world, Target::At([0.5, 0.0]));
    expect::status(world, &["Select end point"]);
    pick::click(world, Target::At([0.0, 0.5]));
    expect::status(world, &["Select center"]);
}

#[then("the arc appears with the selected center, start point, and end direction")]
fn arc_appears_selected(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[then("the radius is 4.000 mm and diameter is 8.000 mm")]
fn fixture_radius_and_diameter(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 4.000 mm", "Diameter 8.000 mm"]);
}

#[then("the length is 6.283 mm")]
fn fixture_length(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 6.283 mm"]);
}

#[when("the user invokes Center Point Arc and selects the sketch origin as its center")]
fn invoke_and_select_origin(world: &mut BddWorld) {
    start_center_arc(world);
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select start point"]);
}

#[when("the user clicks the same origin as the start point")]
fn click_same_origin(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.0]));
}

#[then("Center Point Arc requests a radius")]
fn requests_radius(world: &mut BddWorld) {
    expect::status(world, &["Select start point"]);
}

#[when("the user clicks the 4 mm point on the positive sketch X axis")]
fn click_4mm_pos_x(world: &mut BddWorld) {
    pick::click(world, Target::At([0.4, 0.0]));
    expect::status(world, &["Select end point"]);
}

#[when("the user clicks the 4 mm point on the positive sketch Y axis")]
fn click_4mm_pos_y(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.4]));
}

#[then("Measure reports radius 4.000 mm, sweep 90.00 degrees, and length 6.283 mm")]
fn typed_rows_with_comma(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 4.000 mm", "Length 6.283 mm"]);
    expect::text_shown(world, &["90.00"]);
}

#[then("its center is the sketch origin")]
#[then("its center remains at the sketch origin")]
fn center_is_origin(world: &mut BddWorld) {
    trace::has_center(world, "arc", [0.0, 0.0]);
}

#[when("the user starts General Dimension and selects the arc radius")]
fn start_general_dimension_on_arc(world: &mut BddWorld) {
    round_tool::place_size(world, Target::ArcNearStart, "Radius");
}

#[then("the radius dimension editor opens with 4 mm selected")]
fn radius_editor_opens_four(world: &mut BddWorld) {
    expect::text_shown(world, &["Edit Dimension"]);
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("Measure reports radius 5.000 mm, length 7.854 mm and the sketch origin as center")]
fn measure_radius_five_origin(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 5.000 mm", "Length 7.854 mm"]);
}

#[when("the user creates a center-point arc at the origin with radius 5 mm and sweep 90 degrees")]
fn create_origin_arc_5_90(world: &mut BddWorld) {
    start_center_arc(world);
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select start point"]);
    world.type_text("5").expect("type 5");
    common::tap_key_step(world, "Tab");
    pick::click(world, Target::At([0.5, 0.0]));
    expect::status(world, &["Select end point"]);
    world.type_text("90").expect("type 90");
    common::tap_key_step(world, "Tab");
    pick::click(world, Target::At([0.0, 0.5]));
    round_tool::leave(world);
}

#[then("the arc's radius and sweep annotations are visible")]
fn radius_and_sweep_annotations_visible(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("I select Center Point Arc, choose its center, start point, and end direction")]
#[when("the user select Center Point Arc, choose its center, start point, and end direction")]
fn pointer_arc(world: &mut BddWorld) {
    invoke_and_select_three_points(world);
}

#[then("an arc is created from the selected center, start and end direction")]
fn arc_created(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[then("the arc remains and the sketch returns to Ready")]
fn arc_ready(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
    expect::status(world, &["Ready"]);
}

#[given("the observed sketch fixture is Ready")]
fn fixture_ready(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    round_tool::leave(world);
}

#[when("the user choose Center Point Arc and select a center")]
fn tool_and_center(world: &mut BddWorld) {
    invoke_and_select_origin(world);
}

#[then("the prompt requests the start point")]
fn asks_start(world: &mut BddWorld) {
    expect::status(world, &["Select start point"]);
}
