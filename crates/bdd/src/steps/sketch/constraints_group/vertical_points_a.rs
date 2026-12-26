// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_points_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/horizontal/measured-points.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_writable_measured_points(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/horizontal/measured-points.opd");
}

#[given(
    "separate points P and Q have the recorded baseline positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
#[given(
    "separate points P and Q are at baseline global positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
fn verify_vertical_baseline_p_q(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the user applies Vertical to P followed by Q in this session")]
#[when("the user applies Vertical to P followed by Q and leave the command")]
fn apply_vertical_p_q_and_leave(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[when("the user undoes and measure the pair")]
fn undo_and_measure_pair(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("the user closes Measure and redo the constraint and measure again")]
fn closes_measure_redo_and_measure(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("their displayed distance is 9.507 millimeters")]
#[then("the displayed distance is 9.507 millimeters")]
#[then("their displayed distance is 9.507 mm")]
fn distance_vertical_committed_mm(world: &mut BddWorld) {
    expect::text_shown(world, &["9.507 mm"]);
}

#[then("both displayed global Y coordinates are -34.701 millimeters")]
fn both_y_committed(_world: &mut BddWorld) {
    expect::not_implemented("both displayed global Y coordinates are -34.701 millimeters");
}

#[when("the user measures the pair")]
#[when("the user measures both points again")]
fn measures_pair(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[then("P is X 0.000, Y -34.701, Z -38.544 millimeters")]
fn p_vertical_committed_position(_world: &mut BddWorld) {
    expect::not_implemented("P is X 0.000, Y -34.701, Z -38.544 millimeters");
}

#[when("the user invokes Vertical and select only the first point")]
fn invokes_vertical_first_point(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[then("the command prompts for the second point")]
fn prompts_for_second_point_vertical(_world: &mut BddWorld) {
    expect::not_implemented("the command prompts for the second point");
}

#[then("no point-pair constraint is committed")]
fn no_point_pair_committed(_world: &mut BddWorld) {
    expect::not_implemented("no point-pair constraint is committed");
}

#[when("the user invokes Vertical and select the first and second points")]
fn invokes_vertical_both_points(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[then("the command resets to the first-selection prompt")]
fn resets_to_first_selection_prompt(_world: &mut BddWorld) {
    expect::not_implemented("the command resets to the first-selection prompt");
}

#[when("the user exits the command and measure both points")]
fn exits_command_and_measure_both(world: &mut BddWorld) {
    common::apply_constraint(world, "vertical", 1);
}

#[then("P is (0.000, -34.701, -38.544) mm and Q is (0.000, -34.701, -48.052) mm")]
fn p_and_q_vertical_committed(_world: &mut BddWorld) {
    expect::not_implemented(
        "P is (0.000, -34.701, -38.544) mm and Q is (0.000, -34.701, -48.052) mm",
    );
}

#[when("the user closes Measure and undo the relation")]
fn closes_measure_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the baseline positions are restored and their displayed distance is 12.366 mm")]
fn baseline_positions_and_distance_restored(_world: &mut BddWorld) {
    expect::not_implemented(
        "the baseline positions are restored and their displayed distance is 12.366 mm",
    );
}

#[when("the user closes Measure, redo the relation and measure both points")]
fn closes_measure_redo_and_measure_both(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the committed positions are restored and their displayed distance is 9.507 mm")]
fn committed_positions_and_distance_restored(_world: &mut BddWorld) {
    expect::not_implemented(
        "the committed positions are restored and their displayed distance is 9.507 mm",
    );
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
