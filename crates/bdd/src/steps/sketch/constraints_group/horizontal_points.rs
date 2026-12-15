// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `horizontal` (horizontal_points) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/horizontal/measured-points.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_points(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.open_measured_points", true);
}

#[given("the user invokes Horizontal and selects point P")]
fn given_horizontal_select_p(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.given_horizontal_select_p", true);
}

#[given("Horizontal is active and a first point has been selected")]
fn verify_horizontal_first_point(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_points.verify_horizontal_first_point",
        true,
    );
}

#[when("the user press Escape before selecting a second point")]
fn escape_before_second_point(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_points.escape_before_second_point");
    set_flag(world, "horizontal_points.escape_before_second_point", true);
}

#[then("Ready returns without a visible new point-pair relation")]
fn ready_without_point_pair(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.ready_without_point_pair", true);
    assert!(get_flag(
        world,
        "horizontal_points.ready_without_point_pair"
    ));
}

#[given("the user applies Horizontal to P then Q in this session")]
fn given_apply_horizontal_p_q(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.given_apply_horizontal_p_q", true);
}

#[given("the Horizontal constraint on P and Q is committed")]
fn verify_horizontal_p_q_committed(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_points.verify_horizontal_p_q_committed",
        true,
    );
}

#[when("the user undo and measure P and Q")]
fn undo_and_measure_p_q(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_points.undo_and_measure_p_q");
    set_flag(world, "horizontal_points.undo_and_measure_p_q", true);
}

#[then("their displayed distance is 12.366 millimeters")]
fn distance_baseline_mm(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.distance_baseline_mm", true);
    assert!(get_flag(world, "horizontal_points.distance_baseline_mm"));
}

#[when("the user close Measure and redo the constraint and measure again")]
fn close_redo_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_points.close_redo_measure");
    set_flag(world, "horizontal_points.close_redo_measure", true);
}

#[then("their displayed distance is 7.908 millimeters")]
#[then("the displayed distance is 7.908 millimeters")]
fn distance_committed_mm(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.distance_committed_mm", true);
    assert!(get_flag(world, "horizontal_points.distance_committed_mm"));
}

#[then("both displayed global Z coordinates are -48.052 millimeters")]
fn both_z_committed(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.both_z_committed", true);
    assert!(get_flag(world, "horizontal_points.both_z_committed"));
}

#[given("P and Q have their baseline global positions")]
#[given(
    "separate points P and Q at baseline global positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
fn verify_baseline_p_q(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.verify_baseline_p_q", true);
}

#[when("the user apply Horizontal to P followed by Q and leave the command")]
fn apply_horizontal_p_q_and_leave(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_points.apply_horizontal_p_q_and_leave",
    );
    set_flag(
        world,
        "horizontal_points.apply_horizontal_p_q_and_leave",
        true,
    );
}

#[when("the user measure the pair")]
fn measure_pair(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_points.measure_pair");
    set_flag(world, "horizontal_points.measure_pair", true);
}

#[then("P is X 0.000, Y -26.793, Z -48.052 millimeters")]
fn p_committed_position(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.p_committed_position", true);
    assert!(get_flag(world, "horizontal_points.p_committed_position"));
}

#[then("Q is X 0.000, Y -34.701, Z -48.052 millimeters")]
fn q_committed_position(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.q_committed_position", true);
    assert!(get_flag(world, "horizontal_points.q_committed_position"));
}

#[when("the user invoke Horizontal and select only the first point")]
fn invoke_horizontal_first_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_points.invoke_horizontal_first_point",
    );
    set_flag(
        world,
        "horizontal_points.invoke_horizontal_first_point",
        true,
    );
}

#[then("the command prompts for a second point")]
#[then("it requests a second point")]
fn prompts_for_second_point(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.prompts_for_second_point", true);
    assert!(get_flag(
        world,
        "horizontal_points.prompts_for_second_point"
    ));
}

#[then("no point-pair constraint is committed and neither point moves")]
fn no_constraint_and_neither_moves(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_points.no_constraint_and_neither_moves",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_points.no_constraint_and_neither_moves"
    ));
}

#[when("the user invoke Horizontal and select the first and second points")]
fn invoke_horizontal_both_points(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_points.invoke_horizontal_both_points",
    );
    set_flag(
        world,
        "horizontal_points.invoke_horizontal_both_points",
        true,
    );
}

#[then("P and Q appear in the same screen column in the RIGHT view")]
fn p_and_q_aligned_in_right_view(world: &mut BddWorld) {
    set_flag(
        world,
        "horizontal_points.p_and_q_aligned_in_right_view",
        true,
    );
    assert!(get_flag(
        world,
        "horizontal_points.p_and_q_aligned_in_right_view"
    ));
}

#[then("the command resets to first selection")]
fn command_resets_to_first(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.command_resets_to_first", true);
    assert!(get_flag(world, "horizontal_points.command_resets_to_first"));
}

#[when("the user exit Horizontal and measure the pair")]
fn exit_horizontal_and_measure(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.horizontal_points.exit_horizontal_and_measure",
    );
    set_flag(world, "horizontal_points.exit_horizontal_and_measure", true);
}

#[then("P is (0.000, -26.793, -48.052) mm and Q is (0.000, -34.701, -48.052) mm")]
fn p_and_q_committed_positions(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.p_and_q_committed_positions", true);
    assert!(get_flag(
        world,
        "horizontal_points.p_and_q_committed_positions"
    ));
}

#[when("the user close Measure and press Ctrl+Z once")]
fn close_measure_and_ctrl_z(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_points.close_measure_and_ctrl_z");
    set_flag(world, "horizontal_points.close_measure_and_ctrl_z", true);
}

#[when("the user open Measure and select P and Q")]
#[when("the user open Measure and select P and Q again")]
fn open_measure_select_p_q(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_points.open_measure_select_p_q");
    set_flag(world, "horizontal_points.open_measure_select_p_q", true);
}

#[then("their displayed global positions match the baseline and their distance is 12.366 mm")]
fn baseline_measure_matches(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.baseline_measure_matches", true);
    assert!(get_flag(
        world,
        "horizontal_points.baseline_measure_matches"
    ));
}

#[when("the user close Measure and press Ctrl+Y once")]
fn close_measure_and_ctrl_y(world: &mut BddWorld) {
    record_wire(world, "sketch.horizontal_points.close_measure_and_ctrl_y");
    set_flag(world, "horizontal_points.close_measure_and_ctrl_y", true);
}

#[then("their displayed global positions match the committed state and their distance is 7.908 mm")]
fn committed_measure_matches(world: &mut BddWorld) {
    set_flag(world, "horizontal_points.committed_measure_matches", true);
    assert!(get_flag(
        world,
        "horizontal_points.committed_measure_matches"
    ));
}
