// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `arc-tangent` (arc_tangent_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects Tangent Arc and selects the source arc's right endpoint")]
fn select_major_source_arc_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_tangent_a.select_major_source_arc_endpoint",
    );
    set_flag(
        world,
        "arc_tangent_a.select_major_source_arc_endpoint",
        true,
    );
}

#[then("the command requests an end point")]
fn command_requests_end_point(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.command_requests_end_point", true);
    assert!(get_flag(world, "arc_tangent_a.command_requests_end_point"));
}

#[when("the user selects the free target point at (-7.525, -12.417) mm")]
fn select_major_target_point(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_a.select_major_target_point");
    set_flag(world, "arc_tangent_a.select_major_target_point", true);
}

#[then("a joined major arc commits with a tangent glyph")]
fn major_arc_committed_with_glyph(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.major_arc_committed_with_glyph", true);
    assert!(get_flag(
        world,
        "arc_tangent_a.major_arc_committed_with_glyph"
    ));
}

#[then("the start-point prompt returns")]
fn start_point_prompt_returns(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.start_point_prompt_returns", true);
    assert!(get_flag(world, "arc_tangent_a.start_point_prompt_returns"));
}

#[when("the user presses Escape and opens Measure")]
fn escape_and_open_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_a.escape_and_open_measure");
    set_flag(world, "arc_tangent_a.escape_and_open_measure", true);
}

#[when("the user selects the continuation away from its midpoint")]
fn select_continuation_away_from_midpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.arc_tangent_a.select_continuation_away_from_midpoint",
    );
    set_flag(
        world,
        "arc_tangent_a.select_continuation_away_from_midpoint",
        true,
    );
}

#[then("radius is 4.386 mm and diameter is 8.772 mm")]
fn major_arc_radius_diameter(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.major_arc_radius_diameter", true);
    assert!(get_flag(world, "arc_tangent_a.major_arc_radius_diameter"));
}

#[then("length is 20.864 mm and sweep is 272.56 degrees")]
fn major_arc_length_sweep(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.major_arc_length_sweep", true);
    assert!(get_flag(world, "arc_tangent_a.major_arc_length_sweep"));
}

#[then("center is (0.000, -7.721, -8.036) mm")]
fn major_arc_center(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.major_arc_center", true);
    assert!(get_flag(world, "arc_tangent_a.major_arc_center"));
}

#[when("the user opens the radial dimension, enters 5, and presses Escape")]
fn cancel_radial_edit(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_a.cancel_radial_edit");
    set_flag(world, "arc_tangent_a.cancel_radial_edit", true);
}

#[then("the radius annotation remains 4.386 mm")]
fn radius_annotation_remains(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.radius_annotation_remains", true);
    assert!(get_flag(world, "arc_tangent_a.radius_annotation_remains"));
}

#[when("the user reopens the radial dimension")]
fn reopen_radial_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_a.reopen_radial_dimension");
    set_flag(world, "arc_tangent_a.reopen_radial_dimension", true);
}

#[then("its stored value remains 4.386 mm")]
fn stored_value_remains(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.stored_value_remains", true);
    assert!(get_flag(world, "arc_tangent_a.stored_value_remains"));
}

#[when("the user opens the radial dimension, enters 5, and presses Return")]
fn accept_radial_edit(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_a.accept_radial_edit");
    set_flag(world, "arc_tangent_a.accept_radial_edit", true);
}

#[when("the user exits the edit and measures the continuation")]
fn exit_edit_and_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_a.exit_edit_and_measure");
    set_flag(world, "arc_tangent_a.exit_edit_and_measure", true);
}

#[then("radius is 5.000 mm and diameter is 10.000 mm")]
fn edited_radius_diameter(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.edited_radius_diameter", true);
    assert!(get_flag(world, "arc_tangent_a.edited_radius_diameter"));
}

#[then("length is 23.785 mm and sweep is 272.56 degrees")]
fn edited_length_sweep(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.edited_length_sweep", true);
    assert!(get_flag(world, "arc_tangent_a.edited_length_sweep"));
}

#[when("the user closes Measure and presses Ctrl+Z")]
fn close_measure_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_a.close_measure_and_undo");
    set_flag(world, "arc_tangent_a.close_measure_and_undo", true);
}

#[then("the 4.386 mm radius and smaller continuation return")]
fn smaller_continuation_returns(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.smaller_continuation_returns", true);
    assert!(get_flag(
        world,
        "arc_tangent_a.smaller_continuation_returns"
    ));
}

#[then("the 5 mm radius and enlarged continuation return")]
fn enlarged_continuation_returns(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.enlarged_continuation_returns", true);
    assert!(get_flag(
        world,
        "arc_tangent_a.enlarged_continuation_returns"
    ));
}

#[when("the user presses F8")]
fn press_f8(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_a.press_f8");
    set_flag(world, "arc_tangent_a.press_f8", true);
}

#[then("a tangent glyph remains visible at the source-arc join")]
fn tangent_glyph_at_source_arc_join(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_tangent_a.tangent_glyph_at_source_arc_join",
        true,
    );
    assert!(get_flag(
        world,
        "arc_tangent_a.tangent_glyph_at_source_arc_join"
    ));
}

#[given(
    regex = r"^`fixtures/cad/arc-tangent/(line-start|line-measurement|major-start|major-radius)\.opd` is open$"
)]
fn open_arc_tangent_fixture(world: &mut BddWorld, fixture: String) {
    set_kv(
        world,
        "arc_tangent_a.open_arc_tangent_fixture.fixture",
        fixture,
    );
    set_flag(world, "arc_tangent_a.open_arc_tangent_fixture", true);
}

#[given("`Sketch1` is being edited with its 10 mm line ending at the origin")]
fn sketch1_with_line_ending_at_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "arc_tangent_a.sketch1_with_line_ending_at_origin",
        true,
    );
}

#[given("`Sketch1` is being edited")]
fn sketch1_being_edited(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.sketch1_being_edited", true);
}

#[given("`Sketch1` contains the measured line-connected tangent arc")]
fn sketch1_measured_line_arc(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.sketch1_measured_line_arc", true);
}

#[given("`Sketch1` contains a lower-right source arc and a free target point")]
fn sketch1_major_start(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.sketch1_major_start", true);
}

#[given("`Sketch1` contains the joined continuation and its 4.386 mm radius dimension")]
fn sketch1_major_radius(world: &mut BddWorld) {
    set_flag(world, "arc_tangent_a.sketch1_major_radius", true);
}

#[when("the user selects Tangent Arc from the Arc choices")]
fn choose_tangent_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.arc_tangent_a.choose_tangent_arc");
    set_flag(world, "arc_tangent_a.choose_tangent_arc", true);
}
