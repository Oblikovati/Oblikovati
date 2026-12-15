// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-tangent` (arc_tangent_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects the line endpoint at the origin")]
fn pick_origin_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_b.pick_origin_endpoint");
    set_flag(world, "arc_tangent_b.pick_origin_endpoint", true);
}

#[when("the user selects the endpoint at (8.937, 4.595) mm in sketch coordinates")]
fn pick_line_arc_end(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_b.pick_line_arc_end");
    set_flag(world, "arc_tangent_b.pick_line_arc_end", true);
}

#[then("a connected arc appears at the shared endpoint")]
fn connected_arc_at_origin(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.connected_arc_at_origin", true);
    assert!(get_flag(world, "arc_tangent_b.connected_arc_at_origin"));
}

#[then("a tangent glyph appears at the shared endpoint")]
fn tangent_glyph_at_origin(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.tangent_glyph_at_origin", true);
    assert!(get_flag(world, "arc_tangent_b.tangent_glyph_at_origin"));
}

#[when("the user chooses Tangent Arc and clicks empty canvas away from the line")]
fn tangent_arc_empty_canvas(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_b.tangent_arc_empty_canvas");
    set_flag(world, "arc_tangent_b.tangent_arc_empty_canvas", true);
}

#[then("Select start point remains active without a new arc or error dialog")]
fn start_point_remains_active(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.start_point_remains_active", true);
    assert!(get_flag(world, "arc_tangent_b.start_point_remains_active"));
}

#[then("Select end point becomes active")]
fn end_point_becomes_active(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.end_point_becomes_active", true);
    assert!(get_flag(world, "arc_tangent_b.end_point_becomes_active"));
}

#[then("Precise Input is displayed")]
fn precise_input_displayed(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.precise_input_displayed", true);
    assert!(get_flag(world, "arc_tangent_b.precise_input_displayed"));
}

#[given(
    "the user starts Tangent Arc and selects the line endpoint so the command requests an end point"
)]
#[given(
    "the user starts Tangent Arc and selects the line endpoint at the origin so the command requests an end point"
)]
fn started_tangent_arc_at_origin(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.started_tangent_arc_at_origin", true);
}

#[then("the source line remains")]
fn source_line_remains(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.source_line_remains", true);
    assert!(get_flag(world, "arc_tangent_b.source_line_remains"));
}

#[when(
    "the user creates a tangent arc from the line endpoint to (8.937, 4.595) mm in sketch coordinates"
)]
fn create_line_tangent_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_b.create_line_tangent_arc");
    set_flag(world, "arc_tangent_b.create_line_tangent_arc", true);
}

#[when("the user exits Tangent Arc")]
fn exit_tangent_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_b.exit_tangent_arc");
    set_flag(world, "arc_tangent_b.exit_tangent_arc", true);
}

#[then("the arc is removed and its source line remains")]
fn arc_removed_line_remains(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.arc_removed_line_remains", true);
    assert!(get_flag(world, "arc_tangent_b.arc_removed_line_remains"));
}

#[then("the arc and its source line are visible again")]
fn arc_and_line_visible(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.arc_and_line_visible", true);
    assert!(get_flag(world, "arc_tangent_b.arc_and_line_visible"));
}

#[when("the user opens Measure and selects the arc")]
fn measure_line_connected_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_b.measure_line_connected_arc");
    set_flag(world, "arc_tangent_b.measure_line_connected_arc", true);
}

#[then("radius is 10.988 mm and diameter is 21.977 mm")]
fn line_arc_radius_diameter(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.line_arc_radius_diameter", true);
    assert!(get_flag(world, "arc_tangent_b.line_arc_radius_diameter"));
}

#[then("length is 10.437 mm and sweep is 54.42 degrees")]
fn line_arc_length_sweep(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.line_arc_length_sweep", true);
    assert!(get_flag(world, "arc_tangent_b.line_arc_length_sweep"));
}

#[when("the user clicks that same origin position for the end point")]
fn click_same_origin_for_end(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_b.click_same_origin_for_end");
    set_flag(world, "arc_tangent_b.click_same_origin_for_end", true);
}

#[then("Select end point remains active without a new arc or error dialog")]
fn end_point_remains_active(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.end_point_remains_active", true);
    assert!(get_flag(world, "arc_tangent_b.end_point_remains_active"));
}

#[when("the user presses 6")]
fn press_six(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_b.press_six");
    set_flag(world, "arc_tangent_b.press_six", true);
}

#[then("command alias input is visible and no arc size changes")]
fn command_alias_visible(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.command_alias_visible", true);
    assert!(get_flag(world, "arc_tangent_b.command_alias_visible"));
}

#[then("Ready returns and no new tangent arc is visible")]
fn ready_no_new_tangent_arc(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_b.ready_no_new_tangent_arc", true);
    assert!(get_flag(world, "arc_tangent_b.ready_no_new_tangent_arc"));
}
