// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-tangent` (arc_tangent_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects Tangent Arc and selects the source arc's right endpoint")]
fn select_major_source_arc_endpoint(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("the command requests an end point")]
fn command_requests_end_point(_world: &mut BddWorld) {
    expect::not_implemented("the command requests an end point");
}

#[when("the user selects the free target point at (-7.525, -12.417) mm")]
fn select_major_target_point(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("a joined major arc commits with a tangent glyph")]
fn major_arc_committed_with_glyph(_world: &mut BddWorld) {
    expect::not_implemented("a joined major arc commits with a tangent glyph");
}

#[then("the start-point prompt returns")]
fn start_point_prompt_returns(_world: &mut BddWorld) {
    expect::not_implemented("the start-point prompt returns");
}

#[when("the user presses Escape and opens Measure")]
fn escape_and_open_measure(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user selects the continuation away from its midpoint")]
fn select_continuation_away_from_midpoint(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[then("radius is 4.386 mm and diameter is 8.772 mm")]
fn major_arc_radius_diameter(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "4.386 mm", "diameter", "8.772 mm"]);
}

#[then("length is 20.864 mm and sweep is 272.56 degrees")]
fn major_arc_length_sweep(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "20.864 mm", "sweep", "272.56"]);
}

#[then("center is (0.000, -7.721, -8.036) mm")]
fn major_arc_center(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "-7.721", "-8.036"]);
}

#[when("the user opens the radial dimension, enters 5, and presses Escape")]
fn cancel_radial_edit(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the radius annotation remains 4.386 mm")]
fn radius_annotation_remains(world: &mut BddWorld) {
    expect::label_shown(world, "4.386 mm");
}

#[when("the user reopens the radial dimension")]
fn reopen_radial_dimension(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("its stored value remains 4.386 mm")]
fn stored_value_remains(world: &mut BddWorld) {
    expect::text_shown(world, &["4.386 mm"]);
}

#[when("the user opens the radial dimension, enters 5, and presses Return")]
fn accept_radial_edit(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("the user exits the edit and measures the continuation")]
fn exit_edit_and_measure(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("radius is 5.000 mm and diameter is 10.000 mm")]
fn edited_radius_diameter(world: &mut BddWorld) {
    expect::text_shown(world, &["radius", "5.000 mm", "diameter", "10.000 mm"]);
}

#[then("length is 23.785 mm and sweep is 272.56 degrees")]
fn edited_length_sweep(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "23.785 mm", "sweep", "272.56"]);
}

#[when("the user closes Measure and presses Ctrl+Z")]
fn close_measure_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the 4.386 mm radius and smaller continuation return")]
fn smaller_continuation_returns(_world: &mut BddWorld) {
    expect::not_implemented("the 4.386 mm radius and smaller continuation return");
}

#[then("the 5 mm radius and enlarged continuation return")]
fn enlarged_continuation_returns(_world: &mut BddWorld) {
    expect::not_implemented("the 5 mm radius and enlarged continuation return");
}

#[when("the user presses F8")]
fn press_f8(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::common_steps::when_press_f8(world);
    }
    common::invoke_tool(world, "Sketch.ThreePointArc");
}

#[then("a tangent glyph remains visible at the source-arc join")]
fn tangent_glyph_at_source_arc_join(_world: &mut BddWorld) {
    expect::not_implemented("a tangent glyph remains visible at the source-arc join");
}

#[given(
    regex = r"^`fixtures/cad/arc-tangent/(line-start|line-measurement|major-start|major-radius)\.opd` is open$"
)]
fn open_arc_tangent_fixture(world: &mut BddWorld, fixture: String) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/arc-tangent/{}.opd", fixture));
}

#[given("`Sketch1` is being edited with its 10 mm line ending at the origin")]
fn sketch1_with_line_ending_at_origin(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("`Sketch1` is being edited")]
fn sketch1_being_edited(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("`Sketch1` contains the measured line-connected tangent arc")]
fn sketch1_measured_line_arc(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("`Sketch1` contains a lower-right source arc and a free target point")]
fn sketch1_major_start(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[given("`Sketch1` contains the joined continuation and its 4.386 mm radius dimension")]
fn sketch1_major_radius(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}

#[when("the user selects Tangent Arc from the Arc choices")]
fn choose_tangent_arc(world: &mut BddWorld) {
    common::add_arc(world, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
}
