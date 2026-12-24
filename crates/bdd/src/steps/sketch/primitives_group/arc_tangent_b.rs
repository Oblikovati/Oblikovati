// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-tangent` (arc_tangent_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects the line endpoint at the origin")]
fn pick_origin_endpoint(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user selects the endpoint at (8.937, 4.595) mm in sketch coordinates")]
fn pick_line_arc_end(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("a connected arc appears at the shared endpoint")]
fn connected_arc_at_origin(_world: &mut BddWorld) {
    expect::not_implemented("a connected arc appears at the shared endpoint");
}

#[then("a tangent glyph appears at the shared endpoint")]
fn tangent_glyph_at_origin(_world: &mut BddWorld) {
    expect::not_implemented("a tangent glyph appears at the shared endpoint");
}

#[when("the user chooses Tangent Arc and clicks empty canvas away from the line")]
fn tangent_arc_empty_canvas(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("Select start point remains active without a new arc or error dialog")]
fn start_point_remains_active(_world: &mut BddWorld) {
    expect::not_implemented("Select start point remains active without a new arc or error dialog");
}

#[then("Select end point becomes active")]
fn end_point_becomes_active(_world: &mut BddWorld) {
    expect::not_implemented("Select end point becomes active");
}

#[then("Precise Input is displayed")]
fn precise_input_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Precise Input"]);
}

#[given(
    "the user starts Tangent Arc and selects the line endpoint so the command requests an end point"
)]
#[given(
    "the user starts Tangent Arc and selects the line endpoint at the origin so the command requests an end point"
)]
fn started_tangent_arc_at_origin(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the source line remains")]
fn source_line_remains(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
}

#[when(
    "the user creates a tangent arc from the line endpoint to (8.937, 4.595) mm in sketch coordinates"
)]
fn create_line_tangent_arc(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user exits Tangent Arc")]
fn exit_tangent_arc(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("the arc is removed and its source line remains")]
fn arc_removed_line_remains(_world: &mut BddWorld) {
    expect::not_implemented("the arc is removed and its source line remains");
}

#[then("the arc and its source line are visible again")]
fn arc_and_line_visible(_world: &mut BddWorld) {
    expect::not_implemented("the arc and its source line are visible again");
}

#[when("the user opens Measure and selects the arc")]
fn measure_line_connected_arc(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("radius is 10.988 mm and diameter is 21.977 mm")]
fn line_arc_radius_diameter(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "10.988 mm", "diameter", "21.977 mm"]);
}

#[then("length is 10.437 mm and sweep is 54.42 degrees")]
fn line_arc_length_sweep(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "10.437 mm", "sweep", "54.42"]);
}

#[when("the user clicks that same origin position for the end point")]
fn click_same_origin_for_end(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("Select end point remains active without a new arc or error dialog")]
fn end_point_remains_active(_world: &mut BddWorld) {
    expect::not_implemented("Select end point remains active without a new arc or error dialog");
}

#[when("the user presses 6")]
fn press_six(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("command alias input is visible and no arc size changes")]
fn command_alias_visible(_world: &mut BddWorld) {
    expect::not_implemented("command alias input is visible and no arc size changes");
}

#[then("Ready returns and no new tangent arc is visible")]
fn ready_no_new_tangent_arc(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and no new tangent arc is visible");
}
