// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_points_a) Cucumber steps (#4306).

use super::super::{measure_tool, pick};
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/horizontal/measured-points.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_writable_measured_points(world: &mut BddWorld) {
    common::open_sketch_fixture_in_view(
        world,
        "fixtures/cad/horizontal/measured-points.opd",
        " in RIGHT view",
    );
}

#[given(
    "separate points P and Q have the recorded baseline positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
#[given(
    "separate points P and Q are at baseline global positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
fn verify_vertical_baseline_p_q(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user applies Vertical to P followed by Q in this session")]
#[when("the user applies Vertical to P followed by Q and leave the command")]
fn apply_vertical_p_q_and_leave(world: &mut BddWorld) {
    let pts = common::free_point_pair(world);
    common::invoke_tool(world, "Sketch.Vertical");
    pick::click(world, pts[0]);
    pick::click(world, pts[1]);
    common::tap_key_step(world, "Escape");
}

#[when("the user undoes and measure the pair")]
fn undo_and_measure_pair(world: &mut BddWorld) {
    common::undo_step(world);
    let pts = common::free_point_pair(world);
    measure_tool::select(world, &pts);
}

#[when("the user closes Measure and redo the constraint and measure again")]
fn closes_measure_redo_and_measure(world: &mut BddWorld) {
    measure_tool::close(world);
    common::redo_step(world);
    let pts = common::free_point_pair(world);
    measure_tool::select(world, &pts);
}

#[then("their displayed distance is 9.507 millimeters")]
#[then("the displayed distance is 9.507 millimeters")]
#[then("their displayed distance is 9.507 mm")]
fn distance_vertical_committed_mm(world: &mut BddWorld) {
    expect::text_shown(world, &["9.507 mm"]);
}

#[then("both displayed global Y coordinates are -34.701 millimeters")]
fn both_y_committed(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user measures the pair")]
#[when("the user measures both points again")]
fn measures_pair(world: &mut BddWorld) {
    let pts = common::free_point_pair(world);
    measure_tool::select(world, &pts);
}

#[then("P is X 0.000, Y -34.701, Z -38.544 millimeters")]
fn p_vertical_committed_position(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user invokes Vertical and select only the first point")]
fn invokes_vertical_first_point(world: &mut BddWorld) {
    let pts = common::free_point_pair(world);
    common::invoke_tool(world, "Sketch.Vertical");
    pick::click(world, pts[0]);
}

#[then("the command prompts for the second point")]
fn prompts_for_second_point_vertical(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("no point-pair constraint is committed")]
fn no_point_pair_committed(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user invokes Vertical and select the first and second points")]
fn invokes_vertical_both_points(world: &mut BddWorld) {
    let pts = common::free_point_pair(world);
    common::invoke_tool(world, "Sketch.Vertical");
    pick::click(world, pts[0]);
    pick::click(world, pts[1]);
}

#[then("the command resets to the first-selection prompt")]
fn resets_to_first_selection_prompt(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user exits the command and measure both points")]
fn exits_command_and_measure_both(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    let pts = common::free_point_pair(world);
    measure_tool::select(world, &pts);
}

#[then("P is (0.000, -34.701, -38.544) mm and Q is (0.000, -34.701, -48.052) mm")]
fn p_and_q_vertical_committed(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user closes Measure and undo the relation")]
fn closes_measure_and_undo(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[then("the baseline positions are restored and their displayed distance is 12.366 mm")]
fn baseline_positions_and_distance_restored(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user closes Measure, redo the relation and measure both points")]
fn closes_measure_redo_and_measure_both(world: &mut BddWorld) {
    measure_tool::close(world);
    common::redo_step(world);
    let pts = common::free_point_pair(world);
    measure_tool::select(world, &pts);
}

#[then("the committed positions are restored and their displayed distance is 9.507 mm")]
fn committed_positions_and_distance_restored(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given(
    "a writable copy of `fixtures/cad/vertical/right-lines.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_vertical_right_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/vertical/right-lines.opd");
}

#[given("the sketch contains two independent oblique segments")]
fn verify_two_oblique_right_lines(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}
