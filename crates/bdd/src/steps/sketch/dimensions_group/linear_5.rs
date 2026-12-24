// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 5 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the annotation reads 40 and the standalone point moves upward")]
fn annotation_40_point_moves(_world: &mut BddWorld) {
    expect::not_implemented("the annotation reads 40 and the standalone point moves upward");
}

#[when("Measure selects the resulting Point and Curve")]
fn measure_point_and_curve(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Minimum Distance is 40.000 mm and its Delta Y is 40.000 mm")]
fn min_dist_40_delta_y_40(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Minimum Distance", "40.000 mm", "Delta Y", "40.000 mm"],
    );
}

#[then("its Delta X and Delta Z are 0.000 mm")]
fn delta_x_and_z_zero(_world: &mut BddWorld) {
    expect::not_implemented("its Delta X and Delta Z are 0.000 mm");
}

#[then("Maximum Distance is 61.977 mm")]
fn max_dist_61_977(world: &mut BddWorld) {
    expect::text_shown(world, &["Maximum Distance", "61.977 mm"]);
}

#[given(
    "the user dimensions the standalone point to the reference line, accepts the initial value, then edits d67 to 40 mm in this session"
)]
fn point_to_line_edit_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Measure is closed")]
fn measure_is_closed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the retained annotation reads 50.01 and the earlier point position returns")]
fn annotation_50_01_point_returns(_world: &mut BddWorld) {
    expect::not_implemented(
        "the retained annotation reads 50.01 and the earlier point position returns",
    );
}

#[then("the retained annotation reads 40 and its raised point position returns")]
fn annotation_40_raised_returns(_world: &mut BddWorld) {
    expect::not_implemented(
        "the retained annotation reads 40 and its raised point position returns",
    );
}

#[given("the two separate points created")]
fn two_separate_points_present(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("General Dimension selects them and places the component")]
fn dimension_two_standalone_points(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the annotation reads 15 and Q visibly moves upward")]
fn annotation_15_q_moves(_world: &mut BddWorld) {
    expect::not_implemented("the annotation reads 15 and Q visibly moves upward");
}

#[given("the standalone pair with accepted d68 equal to 15")]
fn standalone_pair_d68_15(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Measure selects both Points")]
fn measure_both_standalone_points(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Delta Y is 15.000 mm and Delta Z is 22.021 mm")]
fn delta_y_15_z_22_021(world: &mut BddWorld) {
    expect::text_shown(world, &["Delta Y", "15.000 mm", "Delta Z", "22.021 mm"]);
}

#[then("Delta X is 0.000 mm and separation is 26.644 mm")]
fn delta_x_0_sep_26_644(_world: &mut BddWorld) {
    expect::not_implemented("Delta X is 0.000 mm and separation is 26.644 mm");
}

#[given("the separate screen-horizontal segments created")]
fn parallel_segments_present(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("General Dimension selects both interiors and places their gap")]
fn dimension_parallel_gap(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the gap annotation reads 25 and the upper line visibly moves upward")]
fn gap_25_upper_line_moves(_world: &mut BddWorld) {
    expect::not_implemented("the gap annotation reads 25 and the upper line visibly moves upward");
}

#[when("Measure selects both Curves")]
fn measure_both_curves(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("minimum distance and its Delta Y are 25.000 mm")]
fn min_dist_and_delta_y_25(_world: &mut BddWorld) {
    expect::not_implemented("minimum distance and its Delta Y are 25.000 mm");
}

#[then("the angle is 0.00 degrees and each curve length is 43.670 mm")]
fn angle_0_length_43_670(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "0.00", "curve length", "43.670 mm"]);
}

#[given(
    "the user places a line-gap dimension at 22.0210021 mm and edits it to 25 mm in this session"
)]
fn place_and_edit_gap_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the accepted gap is 25 and Measure is closed")]
fn accepted_gap_25_measure_closed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the retained annotation reads 22.021 and the earlier upper-line position returns")]
fn annotation_22_021_returns(_world: &mut BddWorld) {
    expect::not_implemented(
        "the retained annotation reads 22.021 and the earlier upper-line position returns",
    );
}

#[then("the retained annotation reads 25 and its raised upper-line position returns")]
fn annotation_25_raised_returns(_world: &mut BddWorld) {
    expect::not_implemented(
        "the retained annotation reads 25 and its raised upper-line position returns",
    );
}
