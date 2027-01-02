// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 5 (#4306).

use super::super::measure_tool;
use super::{annotation, line_tool, round_tool};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the annotation reads 40 and the standalone point moves upward")]
fn annotation_40_point_moves(world: &mut BddWorld) {
    line_tool::moved_to(world, "40");
}

#[when("Measure selects the resulting Point and Curve")]
fn measure_point_and_curve(world: &mut BddWorld) {
    round_tool::leave(world);
    let mut picks = line_tool::free_points(world);
    picks.push(line_tool::curve(world, 0));
    measure_tool::select(world, &picks);
}

#[then("Minimum Distance is 40.000 mm and its Delta Y is 40.000 mm")]
fn min_dist_40_delta_y_40(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 40.000 mm"]);
    line_tool::deltas(world, &[("Y", "40.000")]);
}

#[then("its Delta X and Delta Z are 0.000 mm")]
fn delta_x_and_z_zero(world: &mut BddWorld) {
    line_tool::deltas(world, &[("X", "0.000"), ("Z", "0.000")]);
}

#[then("Maximum Distance is 61.977 mm")]
fn max_dist_61_977(world: &mut BddWorld) {
    measure_tool::reports(world, &["Maximum Distance 61.977 mm"]);
}

#[given(
    "the user dimensions the standalone point to the reference line, accepts the initial value, then edits d67 to 40 mm in this session"
)]
fn point_to_line_edit_in_session(world: &mut BddWorld) {
    let mut picks = line_tool::free_points(world);
    picks.push(line_tool::curve(world, 0));
    line_tool::select(world, &picks);
    annotation::place_text(world);
    round_tool::editor_holds(world, "d67", "50.0104428 mm");
    line_tool::accept(world);
    annotation::note_shape(world);
    round_tool::change(world, "50.01", "40");
    annotation::shape_changed(world);
}

#[given("Measure is closed")]
fn measure_is_closed(world: &mut BddWorld) {
    assert!(measure_tool::rows(world).is_empty());
}

#[then("the retained annotation reads 50.01 and the earlier point position returns")]
fn annotation_50_01_point_returns(world: &mut BddWorld) {
    annotation::shown(world, &["50.01"]);
    annotation::shape_unmoved(world);
}

#[then("the retained annotation reads 40 and its raised point position returns")]
fn annotation_40_raised_returns(world: &mut BddWorld) {
    line_tool::moved_to(world, "40");
}

#[given("the two separate points created")]
fn two_separate_points_present(world: &mut BddWorld) {
    assert_eq!(line_tool::free_points(world).len(), 2);
}

#[when("General Dimension selects them and places the component")]
fn dimension_two_standalone_points(world: &mut BddWorld) {
    let picks = line_tool::free_points(world);
    line_tool::place_size(world, &picks, "Horizontal");
}

#[then("the annotation reads 15 and Q visibly moves upward")]
fn annotation_15_q_moves(world: &mut BddWorld) {
    line_tool::moved_to(world, "15");
}

#[given("the standalone pair with accepted d68 equal to 15")]
fn standalone_pair_d68_15(world: &mut BddWorld) {
    annotation::shown(world, &["15"]);
}

#[when("Measure selects both Points")]
fn measure_both_standalone_points(world: &mut BddWorld) {
    let picks = line_tool::free_points(world);
    measure_tool::select(world, &picks);
}

#[then("Delta Y is 15.000 mm and Delta Z is 22.021 mm")]
fn delta_y_15_z_22_021(world: &mut BddWorld) {
    line_tool::deltas(world, &[("Y", "15.000"), ("Z", "22.021")]);
}

#[then("Delta X is 0.000 mm and separation is 26.644 mm")]
fn delta_x_0_sep_26_644(world: &mut BddWorld) {
    line_tool::deltas(world, &[("X", "0.000")]);
    measure_tool::reports(world, &["Minimum Distance 26.644 mm"]);
}

#[given("the separate screen-horizontal segments created")]
fn parallel_segments_present(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 2);
}

#[when("General Dimension selects both interiors and places their gap")]
fn dimension_parallel_gap(world: &mut BddWorld) {
    let picks = [0, 1].map(|number| line_tool::curve(world, number));
    annotation::note_shape(world);
    line_tool::select(world, &picks);
    annotation::place_text(world);
}

#[then("the gap annotation reads 25 and the upper line visibly moves upward")]
fn gap_25_upper_line_moves(world: &mut BddWorld) {
    line_tool::moved_to(world, "25");
}

#[when("Measure selects both Curves")]
fn measure_both_curves(world: &mut BddWorld) {
    round_tool::leave(world);
    let picks = [0, 1].map(|number| line_tool::curve(world, number));
    measure_tool::select(world, &picks);
}

#[then("minimum distance and its Delta Y are 25.000 mm")]
fn min_dist_and_delta_y_25(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 25.000 mm"]);
    line_tool::deltas(world, &[("Y", "25.000")]);
}

#[then("the angle is 0.00 degrees and each curve length is 43.670 mm")]
fn angle_0_length_43_670(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 0.00 deg"]);
    let rows = measure_tool::rows(world);
    let lengths = rows.iter().filter(|row| *row == "Length 43.670 mm");
    assert_eq!(lengths.count(), 2, "{rows:?}");
}

#[given(
    "the user places a line-gap dimension at 22.0210021 mm and edits it to 25 mm in this session"
)]
fn place_and_edit_gap_in_session(world: &mut BddWorld) {
    let picks = [0, 1].map(|number| line_tool::curve(world, number));
    annotation::note_shape(world);
    line_tool::select(world, &picks);
    annotation::place_text(world);
    round_tool::editor_holds(world, "d69", "22.0210021 mm");
    annotation::type_value(world, "25");
    round_tool::leave(world);
    annotation::shape_changed(world);
}

#[given("the accepted gap is 25 and Measure is closed")]
fn accepted_gap_25_measure_closed(world: &mut BddWorld) {
    annotation::shown(world, &["25"]);
    assert!(measure_tool::rows(world).is_empty());
}

#[then("the retained annotation reads 22.021 and the earlier upper-line position returns")]
fn annotation_22_021_returns(world: &mut BddWorld) {
    annotation::shown(world, &["22.021"]);
    annotation::shape_unmoved(world);
}

#[then("the retained annotation reads 25 and its raised upper-line position returns")]
fn annotation_25_raised_returns(world: &mut BddWorld) {
    line_tool::moved_to(world, "25");
}
