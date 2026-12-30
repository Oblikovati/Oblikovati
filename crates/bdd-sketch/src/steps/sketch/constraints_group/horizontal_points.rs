// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `horizontal` (horizontal_points) Cucumber steps (#4306).

use super::super::{dimensions_group::round_tool, measure_tool};
use super::{common, point_pair};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const HORIZONTAL: &str = "Sketch.Horizontal";
/// Where Measure shows P and Q after the relation: P takes the height of Q.
const COMMITTED: [&str; 2] = ["(0.000, -26.793, -48.052)", "(0.000, -34.701, -48.052)"];
const BASELINE_DISTANCE: &str = "12.366";

#[given(
    "a copy of `fixtures/cad/horizontal/measured-points.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_points(world: &mut BddWorld) {
    common::open_sketch_fixture_in_view(
        world,
        "fixtures/cad/horizontal/measured-points.opd",
        " in RIGHT view",
    );
}

#[given("the user invokes Horizontal and selects point P")]
fn given_horizontal_select_p(world: &mut BddWorld) {
    point_pair::pick_first(world, HORIZONTAL);
}

#[given("Horizontal is active and a first point has been selected")]
fn verify_horizontal_first_point(world: &mut BddWorld) {
    point_pair::asks_for_second(world);
}

#[when("the user press Escape before selecting a second point")]
fn escape_before_second_point(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready returns without a visible new point-pair relation")]
fn ready_without_point_pair(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    point_pair::has_no_relation(world);
}

#[given("the user applies Horizontal to P then Q in this session")]
fn given_apply_horizontal_p_q(world: &mut BddWorld) {
    point_pair::relate(world, HORIZONTAL);
    round_tool::leave(world);
}

#[given("the Horizontal constraint on P and Q is committed")]
fn verify_horizontal_p_q_committed(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "horizontal", 1);
}

#[when("the user undo and measure P and Q")]
fn undo_and_measure_p_q(world: &mut BddWorld) {
    common::undo_step(world);
    point_pair::measure(world);
}

#[then("their displayed distance is 12.366 millimeters")]
fn distance_baseline_mm(world: &mut BddWorld) {
    point_pair::is_apart(world, BASELINE_DISTANCE);
}

#[when("the user close Measure and redo the constraint and measure again")]
fn close_redo_measure(world: &mut BddWorld) {
    measure_tool::close(world);
    common::redo_step(world);
    point_pair::measure(world);
}

#[then("their displayed distance is 7.908 millimeters")]
#[then("the displayed distance is 7.908 millimeters")]
fn distance_committed_mm(world: &mut BddWorld) {
    point_pair::is_apart(world, "7.908");
}

#[then("both displayed global Z coordinates are -48.052 millimeters")]
fn both_z_committed(world: &mut BddWorld) {
    point_pair::share_coordinate(world, 2, "-48.052");
}

#[given("P and Q have their baseline global positions")]
#[given(
    "separate points P and Q at baseline global positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
fn verify_baseline_p_q(world: &mut BddWorld) {
    point_pair::are_at_baseline(world);
}

#[when("the user apply Horizontal to P followed by Q and leave the command")]
fn apply_horizontal_p_q_and_leave(world: &mut BddWorld) {
    point_pair::relate(world, HORIZONTAL);
    round_tool::leave(world);
}

#[when("the user measure the pair")]
fn measure_pair(world: &mut BddWorld) {
    point_pair::measure(world);
}

#[then("P is X 0.000, Y -26.793, Z -48.052 millimeters")]
fn p_committed_position(world: &mut BddWorld) {
    point_pair::is_at(world, 0, COMMITTED[0]);
}

#[then("Q is X 0.000, Y -34.701, Z -48.052 millimeters")]
fn q_committed_position(world: &mut BddWorld) {
    point_pair::is_at(world, 1, COMMITTED[1]);
}

#[when("the user invoke Horizontal and select only the first point")]
fn invoke_horizontal_first_point(world: &mut BddWorld) {
    point_pair::pick_first(world, HORIZONTAL);
}

#[then("the command prompts for a second point")]
#[then("it requests a second point")]
fn prompts_for_second_point(world: &mut BddWorld) {
    point_pair::asks_for_second(world);
}

#[then("no point-pair constraint is committed and neither point moves")]
fn no_constraint_and_neither_moves(world: &mut BddWorld) {
    point_pair::are_free(world);
}

#[when("the user invoke Horizontal and select the first and second points")]
fn invoke_horizontal_both_points(world: &mut BddWorld) {
    point_pair::relate(world, HORIZONTAL);
}

#[then("P and Q appear in the same screen column in the RIGHT view")]
fn p_and_q_aligned_in_right_view(world: &mut BddWorld) {
    let [first, second] = point_pair::pixels(world);
    let apart = (first[0] - second[0]).abs();
    assert!(
        apart <= 1,
        "column of P and Q: got {first:?} and {second:?}"
    );
}

#[then("the command resets to first selection")]
fn command_resets_to_first(world: &mut BddWorld) {
    point_pair::asks_for_first(world);
}

#[when("the user exit Horizontal and measure the pair")]
fn exit_horizontal_and_measure(world: &mut BddWorld) {
    point_pair::measure(world);
}

#[then("P is (0.000, -26.793, -48.052) mm and Q is (0.000, -34.701, -48.052) mm")]
fn p_and_q_committed_positions(world: &mut BddWorld) {
    point_pair::are_at(world, COMMITTED);
}

#[when("the user close Measure and press Ctrl+Z once")]
fn close_measure_and_ctrl_z(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[when("the user open Measure and select P and Q")]
#[when("the user open Measure and select P and Q again")]
fn open_measure_select_p_q(world: &mut BddWorld) {
    point_pair::measure(world);
}

#[then("their displayed global positions match the baseline and their distance is 12.366 mm")]
fn baseline_measure_matches(world: &mut BddWorld) {
    point_pair::are_at(world, point_pair::BASELINE);
    point_pair::is_apart(world, BASELINE_DISTANCE);
}

#[when("the user close Measure and press Ctrl+Y once")]
fn close_measure_and_ctrl_y(world: &mut BddWorld) {
    measure_tool::close(world);
    common::redo_step(world);
}

#[then("their displayed global positions match the committed state and their distance is 7.908 mm")]
fn committed_measure_matches(world: &mut BddWorld) {
    point_pair::are_at(world, COMMITTED);
    point_pair::is_apart(world, "7.908");
}
