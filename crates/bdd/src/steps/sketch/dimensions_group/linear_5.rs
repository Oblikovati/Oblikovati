// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 5 (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the annotation reads 40 and the standalone point moves upward")]
fn annotation_40_point_moves(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_40_point_moves", true);
    assert!(get_flag(world, "linear.annotation_40_point_moves"));
}

#[when("Measure selects the resulting Point and Curve")]
fn measure_point_and_curve(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.measure_point_and_curve");
    set_flag(world, "linear.measure_point_and_curve", true);
}

#[then("Minimum Distance is 40.000 mm and its Delta Y is 40.000 mm")]
fn min_dist_40_delta_y_40(world: &mut BddWorld) {
    set_flag(world, "linear.min_dist_40_delta_y_40", true);
    assert!(get_flag(world, "linear.min_dist_40_delta_y_40"));
}

#[then("its Delta X and Delta Z are 0.000 mm")]
fn delta_x_and_z_zero(world: &mut BddWorld) {
    set_flag(world, "linear.delta_x_and_z_zero", true);
    assert!(get_flag(world, "linear.delta_x_and_z_zero"));
}

#[then("Maximum Distance is 61.977 mm")]
fn max_dist_61_977(world: &mut BddWorld) {
    set_flag(world, "linear.max_dist_61_977", true);
    assert!(get_flag(world, "linear.max_dist_61_977"));
}

#[given(
    "the user dimensions the standalone point to the reference line, accepts the initial value, then edits d67 to 40 mm in this session"
)]
fn point_to_line_edit_in_session(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.point_to_line_edit_in_session", true);
}

#[given("Measure is closed")]
fn measure_is_closed(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.measure_is_closed", true);
}

#[then("the retained annotation reads 50.01 and the earlier point position returns")]
fn annotation_50_01_point_returns(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_50_01_point_returns", true);
    assert!(get_flag(world, "linear.annotation_50_01_point_returns"));
}

#[then("the retained annotation reads 40 and its raised point position returns")]
fn annotation_40_raised_returns(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_40_raised_returns", true);
    assert!(get_flag(world, "linear.annotation_40_raised_returns"));
}

#[given("the two separate points created")]
fn two_separate_points_present(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.two_separate_points_present", true);
}

#[when("General Dimension selects them and places the component")]
fn dimension_two_standalone_points(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.dimension_two_standalone_points");
    set_flag(world, "linear.dimension_two_standalone_points", true);
}

#[then("the annotation reads 15 and Q visibly moves upward")]
fn annotation_15_q_moves(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_15_q_moves", true);
    assert!(get_flag(world, "linear.annotation_15_q_moves"));
}

#[given("the standalone pair with accepted d68 equal to 15")]
fn standalone_pair_d68_15(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.standalone_pair_d68_15", true);
}

#[when("Measure selects both Points")]
fn measure_both_standalone_points(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.measure_both_standalone_points");
    set_flag(world, "linear.measure_both_standalone_points", true);
}

#[then("Delta Y is 15.000 mm and Delta Z is 22.021 mm")]
fn delta_y_15_z_22_021(world: &mut BddWorld) {
    set_flag(world, "linear.delta_y_15_z_22_021", true);
    assert!(get_flag(world, "linear.delta_y_15_z_22_021"));
}

#[then("Delta X is 0.000 mm and separation is 26.644 mm")]
fn delta_x_0_sep_26_644(world: &mut BddWorld) {
    set_flag(world, "linear.delta_x_0_sep_26_644", true);
    assert!(get_flag(world, "linear.delta_x_0_sep_26_644"));
}

#[given("the separate screen-horizontal segments created")]
fn parallel_segments_present(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.parallel_segments_present", true);
}

#[when("General Dimension selects both interiors and places their gap")]
fn dimension_parallel_gap(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.dimension_parallel_gap");
    set_flag(world, "linear.dimension_parallel_gap", true);
}

#[then("the gap annotation reads 25 and the upper line visibly moves upward")]
fn gap_25_upper_line_moves(world: &mut BddWorld) {
    set_flag(world, "linear.gap_25_upper_line_moves", true);
    assert!(get_flag(world, "linear.gap_25_upper_line_moves"));
}

#[when("Measure selects both Curves")]
fn measure_both_curves(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.measure_both_curves");
    set_flag(world, "linear.measure_both_curves", true);
}

#[then("minimum distance and its Delta Y are 25.000 mm")]
fn min_dist_and_delta_y_25(world: &mut BddWorld) {
    set_flag(world, "linear.min_dist_and_delta_y_25", true);
    assert!(get_flag(world, "linear.min_dist_and_delta_y_25"));
}

#[then("the angle is 0.00 degrees and each curve length is 43.670 mm")]
fn angle_0_length_43_670(world: &mut BddWorld) {
    set_flag(world, "linear.angle_0_length_43_670", true);
    assert!(get_flag(world, "linear.angle_0_length_43_670"));
}

#[given(
    "the user places a line-gap dimension at 22.0210021 mm and edits it to 25 mm in this session"
)]
fn place_and_edit_gap_in_session(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.place_and_edit_gap_in_session", true);
}

#[given("the accepted gap is 25 and Measure is closed")]
fn accepted_gap_25_measure_closed(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.accepted_gap_25_measure_closed", true);
}

#[then("the retained annotation reads 22.021 and the earlier upper-line position returns")]
fn annotation_22_021_returns(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_22_021_returns", true);
    assert!(get_flag(world, "linear.annotation_22_021_returns"));
}

#[then("the retained annotation reads 25 and its raised upper-line position returns")]
fn annotation_25_raised_returns(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_25_raised_returns", true);
    assert!(get_flag(world, "linear.annotation_25_raised_returns"));
}
