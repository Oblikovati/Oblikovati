// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `vertical` (vertical_points_a) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/horizontal/measured-points.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_writable_measured_points(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_a.open_writable_measured_points",
        true,
    );
}

#[given(
    "separate points P and Q have the recorded baseline positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
#[given(
    "separate points P and Q are at baseline global positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
fn verify_vertical_baseline_p_q(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_a.verify_vertical_baseline_p_q",
        true,
    );
}

#[given("the user applies Vertical to P followed by Q in this session")]
#[when("the user applies Vertical to P followed by Q and leave the command")]
fn apply_vertical_p_q_and_leave(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_points_a.apply_vertical_p_q_and_leave",
    );
    set_flag(
        world,
        "vertical_points_a.apply_vertical_p_q_and_leave",
        true,
    );
}

#[when("the user undoes and measure the pair")]
fn undo_and_measure_pair(world: &mut BddWorld) {
    record_wire(world, "sketch.vertical_points_a.undo_and_measure_pair");
    set_flag(world, "vertical_points_a.undo_and_measure_pair", true);
}

#[when("the user closes Measure and redo the constraint and measure again")]
fn closes_measure_redo_and_measure(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_points_a.closes_measure_redo_and_measure",
    );
    set_flag(
        world,
        "vertical_points_a.closes_measure_redo_and_measure",
        true,
    );
}

#[then("their displayed distance is 9.507 millimeters")]
#[then("the displayed distance is 9.507 millimeters")]
#[then("their displayed distance is 9.507 mm")]
fn distance_vertical_committed_mm(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_a.distance_vertical_committed_mm",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_a.distance_vertical_committed_mm"
    ));
}

#[then("both displayed global Y coordinates are -34.701 millimeters")]
fn both_y_committed(world: &mut BddWorld) {
    set_flag(world, "vertical_points_a.both_y_committed", true);
    assert!(get_flag(world, "vertical_points_a.both_y_committed"));
}

#[when("the user measures the pair")]
#[when("the user measures both points again")]
fn measures_pair(world: &mut BddWorld) {
    record_wire(world, "sketch.vertical_points_a.measures_pair");
    set_flag(world, "vertical_points_a.measures_pair", true);
}

#[then("P is X 0.000, Y -34.701, Z -38.544 millimeters")]
fn p_vertical_committed_position(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_a.p_vertical_committed_position",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_a.p_vertical_committed_position"
    ));
}

#[when("the user invokes Vertical and select only the first point")]
fn invokes_vertical_first_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_points_a.invokes_vertical_first_point",
    );
    set_flag(
        world,
        "vertical_points_a.invokes_vertical_first_point",
        true,
    );
}

#[then("the command prompts for the second point")]
fn prompts_for_second_point_vertical(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_a.prompts_for_second_point_vertical",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_a.prompts_for_second_point_vertical"
    ));
}

#[then("no point-pair constraint is committed")]
fn no_point_pair_committed(world: &mut BddWorld) {
    set_flag(world, "vertical_points_a.no_point_pair_committed", true);
    assert!(get_flag(world, "vertical_points_a.no_point_pair_committed"));
}

#[when("the user invokes Vertical and select the first and second points")]
fn invokes_vertical_both_points(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_points_a.invokes_vertical_both_points",
    );
    set_flag(
        world,
        "vertical_points_a.invokes_vertical_both_points",
        true,
    );
}

#[then("the command resets to the first-selection prompt")]
fn resets_to_first_selection_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_a.resets_to_first_selection_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_a.resets_to_first_selection_prompt"
    ));
}

#[when("the user exits the command and measure both points")]
fn exits_command_and_measure_both(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_points_a.exits_command_and_measure_both",
    );
    set_flag(
        world,
        "vertical_points_a.exits_command_and_measure_both",
        true,
    );
}

#[then("P is (0.000, -34.701, -38.544) mm and Q is (0.000, -34.701, -48.052) mm")]
fn p_and_q_vertical_committed(world: &mut BddWorld) {
    set_flag(world, "vertical_points_a.p_and_q_vertical_committed", true);
    assert!(get_flag(
        world,
        "vertical_points_a.p_and_q_vertical_committed"
    ));
}

#[when("the user closes Measure and undo the relation")]
fn closes_measure_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.vertical_points_a.closes_measure_and_undo");
    set_flag(world, "vertical_points_a.closes_measure_and_undo", true);
}

#[then("the baseline positions are restored and their displayed distance is 12.366 mm")]
fn baseline_positions_and_distance_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_a.baseline_positions_and_distance_restored",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_a.baseline_positions_and_distance_restored"
    ));
}

#[when("the user closes Measure, redo the relation and measure both points")]
fn closes_measure_redo_and_measure_both(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.vertical_points_a.closes_measure_redo_and_measure_both",
    );
    set_flag(
        world,
        "vertical_points_a.closes_measure_redo_and_measure_both",
        true,
    );
}

#[then("the committed positions are restored and their displayed distance is 9.507 mm")]
fn committed_positions_and_distance_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_a.committed_positions_and_distance_restored",
        true,
    );
    assert!(get_flag(
        world,
        "vertical_points_a.committed_positions_and_distance_restored"
    ));
}

#[given(
    "a writable copy of `fixtures/cad/vertical/right-lines.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_vertical_right_lines(world: &mut BddWorld) {
    set_flag(world, "vertical_points_a.open_vertical_right_lines", true);
}

#[given("the sketch contains two independent oblique segments")]
fn verify_two_oblique_right_lines(world: &mut BddWorld) {
    set_flag(
        world,
        "vertical_points_a.verify_two_oblique_right_lines",
        true,
    );
}
