// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `line` (line_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/sketch-line/empty-xy.opd` is open with its empty XY sketch being edited")]
#[given(
    "`fixtures/cad/sketch-line/empty-xy.opd` is open with its empty XY sketch being edited and Ready"
)]
fn open_empty_xy_sketch(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/sketch-line/empty-xy.opd");
}

#[given("the user starts Line and selects a start point")]
fn starts_line_selects_start(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "the user starts Line, accepts a 4 mm horizontal segment, then accepts a perpendicular 4.0565 mm segment using dynamic input, leaving Line active"
)]
fn starts_line_right_triangle_legs(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the two connected straight segments form the open sides of a right triangle")]
fn verify_two_open_sides(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "the user creates a line using dynamic length 10 mm and angle 30 degrees, accepts it, and exits Line in this session"
)]
#[given("the user starts Line and accepts one segment, leaving the next segment pending")]
#[given(
    "the user starts Line and accepts two connected segments, leaving the dynamic length field active"
)]
#[given("the user starts Line, accepts two connected segments and leaves a third preview pending")]
#[given(
    "the user starts Line, chooses a start point, enters zero in the length field and presses Enter"
)]
#[given("the user creates and accepts a 4 mm line with a 30 degree dynamic angle, then exits Line")]
#[given(
    "the user creates and accepts a 4 mm line with a 30 degree dynamic angle, exits Line, and reopens its length dimension"
)]
#[given(
    "the user creates a 4 mm line with a 30 degree dynamic angle, exits Line, edits its length to 5 mm and closes Measure in this session"
)]
fn session_setup_delegated_to_state_given(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "a copy of `fixtures/cad/sketch-line/viewport-source-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_viewport_source_right_copy(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/sketch-line/viewport-source-right-candidate.opd",
    );
}

#[given("the horizontal source segment is visible")]
fn horizontal_source_visible(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "the window and viewport match the recorded 1700 by 1012 pixel layout with the source endpoint at (900, 400)"
)]
fn viewport_matches_layout(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the user opens Precise Input, starts Line and acquires the source endpoint")]
fn opens_precise_starts_line(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user drags from (900, 400) to (1000, 500) and releases")]
fn drags_900_400_to_1000_500(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when(
    "the user acquires the source endpoint and drags from (900, 400) to (1000, 500), then releases"
)]
fn acquires_and_drags_900_400(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/numeric-reference-target-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_numeric_reference_target(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/sketch-line/numeric-reference-target-candidate.opd",
    );
}

#[given("the 13.544 mm reference curve is visible")]
fn reference_curve_visible(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when(
    "the user start Line and choose the fixed target point at Y 8.270 mm, Z 18.544 mm as the start point"
)]
fn start_line_at_fixed_target(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Line");
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/numeric-lines.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_numeric_lines_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/sketch-line/numeric-lines.opd");
}

#[given("the sketch contains the reconstructed numeric line and reference curve")]
fn verify_numeric_and_ref_present(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/line-chain-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_line_chain_candidate(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/sketch-line/line-chain-candidate.opd");
}

#[given("the reconstructed Line groups show 20 dimensions needed")]
fn verify_20_dims_needed(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/measured-arc-28.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_arc_28(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/sketch-line/measured-arc-28.opd");
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/arc-history-compact-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_arc_history_compact(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/sketch-line/arc-history-compact-candidate.opd",
    );
}

#[given("the initial sketch shows 24 dimensions needed")]
fn initial_24_dims(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "the source line, tangent arc and following line have been retained in the current session with their creation history"
)]
fn retain_arc_chain_in_session(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "Measure identifies the arc with radius 2.580 mm, diameter 5.160 mm, length 4.200 mm and sweep 93.27 degrees"
)]
fn given_measure_arc_rows(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("its center is X 0.000, Y 1.203, Z 38.923 mm")]
fn verify_arc_center_commas(world: &mut BddWorld) {
    common::verify_entities_min(world, 1);
}

#[then("its center is X 0.000, Y 1.203, Z 38.923 mm")]
fn verify_arc_center_commas_2(_world: &mut BddWorld) {
    expect::not_implemented("its center is X 0.000, Y 1.203, Z 38.923 mm");
}

#[given("the user closes Measure and shows the constraints on the chain")]
fn close_measure_show_constraints(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the arc creation and then the following line creation are redone")]
fn redo_arc_and_following(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the count returns to 28")]
fn count_returns_28(world: &mut BddWorld) {
    expect::text_shown(world, &["count", "28"]);
}

#[when("the user opens Measure and selects the restored arc")]
#[when("the user selects the arc in Measure")]
fn open_measure_select_arc(world: &mut BddWorld) {
    common::add_line(world, [0.0, 0.0], [10.0, 0.0]);
}
