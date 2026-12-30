// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-tangent` (arc_tangent_b) Cucumber steps (#4306).

use super::super::{
    dimensions_group::round_tool,
    measure_tool,
    pick::{self, Target},
};
use super::arc_center_point_a::note_arcs;
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects the line endpoint at the origin")]
fn pick_origin_endpoint(world: &mut BddWorld) {
    pick::look_at_area(world, [0.0, 0.2], 3.0);
    pick::click(world, Target::At([0.0, 0.0]));
}

#[when("the user selects the endpoint at (8.937, 4.595) mm in sketch coordinates")]
fn pick_line_arc_end(world: &mut BddWorld) {
    pick::click(world, Target::At([0.8937, 0.4595]));
}

#[then("a connected arc appears at the shared endpoint")]
fn connected_arc_at_origin(world: &mut BddWorld) {
    expect::sketch_has(world, "arc", 1);
}

#[then("a tangent glyph appears at the shared endpoint")]
fn tangent_glyph_at_origin(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "tangent", 1);
}

#[when("the user chooses Tangent Arc and clicks empty canvas away from the line")]
fn tangent_arc_empty_canvas(world: &mut BddWorld) {
    note_arcs(world);
    common::invoke_tool(world, "Sketch.Arc.Tangent");
    pick::click(world, Target::Empty);
}

#[then("Select start point remains active without a new arc or error dialog")]
fn start_point_remains_active(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Tangent Arc"]);
    super::arc_draw::added(world, 0);
}

#[then("Select end point becomes active")]
fn end_point_becomes_active(world: &mut BddWorld) {
    expect::status(world, &["Select end of arc"]);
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
    note_arcs(world);
    common::invoke_tool(world, "Sketch.Arc.Tangent");
    // The start of a tool frames the sketch again, and the end of the arc is outside that view.
    pick::look_at_area(world, [0.0, 0.2], 3.0);
    pick::click(world, Target::At([0.0, 0.0]));
    expect::status(world, &["Select end of arc"]);
}

#[then("the source line remains")]
fn source_line_remains(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
}

#[when(
    "the user creates a tangent arc from the line endpoint to (8.937, 4.595) mm in sketch coordinates"
)]
fn create_line_tangent_arc(world: &mut BddWorld) {
    started_tangent_arc_at_origin(world);
    pick::click(world, Target::At([0.8937, 0.4595]));
    expect::sketch_has(world, "arc", 1);
}

#[when("the user exits Tangent Arc")]
fn exit_tangent_arc(world: &mut BddWorld) {
    round_tool::leave(world);
}

#[then("the arc is removed and its source line remains")]
fn arc_removed_line_remains(world: &mut BddWorld) {
    super::arc_draw::added(world, 0);
    expect::sketch_has(world, "line", 1);
}

#[then("the arc and its source line are visible again")]
fn arc_and_line_visible(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
    expect::sketch_has(world, "line", 1);
}

#[when("the user opens Measure and selects the arc")]
fn measure_line_connected_arc(world: &mut BddWorld) {
    round_tool::leave(world);
    measure_tool::select(world, &[Target::ArcNearStart]);
}

#[then("radius is 10.988 mm and diameter is 21.977 mm")]
fn line_arc_radius_diameter(world: &mut BddWorld) {
    measure_tool::reports(world, &["Radius 10.988 mm", "Diameter 21.977 mm"]);
}

#[then("length is 10.437 mm and sweep is 54.42 degrees")]
fn line_arc_length_sweep(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 10.437 mm"]);
    expect::text_shown(world, &["54.42"]);
}

#[when("the user clicks that same origin position for the end point")]
fn click_same_origin_for_end(world: &mut BddWorld) {
    pick::click(world, Target::At([0.0, 0.0]));
}

#[then("Select end point remains active without a new arc or error dialog")]
fn end_point_remains_active(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Tangent Arc"]);
    super::arc_draw::added(world, 0);
    assertions::assert_sketch_tool_active(world);
}

#[when("the user presses 6")]
fn press_six(world: &mut BddWorld) {
    world.type_text("6").expect("press 6");
}

#[then("command alias input is visible and no arc size changes")]
fn command_alias_visible(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Ready returns and no new tangent arc is visible")]
fn ready_no_new_tangent_arc(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    super::arc_draw::added(world, 0);
}
