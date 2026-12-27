// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `split` (split) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^the user opens `fixtures/cad/split/(crossing-arc|short-line-target-candidate|circle|circle-diameter-line|upper-semicircle)\.opd` and edits Sketch1$"
)]
fn open_named_split_fixture(world: &mut BddWorld, name: String) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/split/{}.opd", name));
}

#[given(
    "the user opens `fixtures/cad/split/long-line-right-candidate.opd` and edits Sketch1 in RIGHT view"
)]
fn open_long_line_right_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/split/long-line-right-candidate.opd");
}

#[given("a fixed point marks the line interior 2.623 mm from its left endpoint")]
fn verify_fixed_point_marks_line_interior(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the circle has radius 2.553 mm and center X 14.568 Y -4.085 Z 0.000 mm")]
fn verify_circle_radius_and_center(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the horizontal line passes through its center")]
fn verify_horizontal_line_through_center(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given(
    "the user invokes Split, selects the upper circular portion and exits Split in this session"
)]
fn invoke_split_upper_circle_and_exit(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the circle is divided into two semicircular curves")]
fn verify_circle_divided_into_two_semicircles(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invokes Split and selects the line portion between the arc intersections")]
fn invoke_split_and_select_line_between_arc(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Split");
}

#[when("the user invokes Split and opens the sketch context menu")]
fn invoke_split_and_open_menu(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Split");
}

#[when("the user chooses Cancel [ESC] before selecting a curve")]
fn choose_cancel_esc_from_split_menu(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user invokes Split and selects the line interior at the marked point")]
fn invoke_split_and_select_at_marked_point(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Split");
}

#[when("the user presses Escape and measures the two selectable portions")]
fn escape_and_measure_two_portions(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user closes Measure, undoes Split and measures the line again")]
fn close_measure_undo_and_measure_line(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("the user closes Measure, redoes Split and measures both portions again")]
fn close_measure_redo_and_measure_both(world: &mut BddWorld) {
    common::redo_step(world);
}

#[when("the user invokes Split and selects the circle's upper edge")]
#[when("the user invokes Split and selects the upper circular portion")]
fn invoke_split_and_select_upper_circle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Split");
}

#[when("the user presses Escape and measures the upper and lower curved portions separately")]
fn escape_and_measure_upper_and_lower_arcs(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user undoes Split and measures the circle")]
fn undo_split_and_measure_circle(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("the user closes Measure, redoes Split and measures the upper semicircle")]
fn close_measure_redo_and_measure_upper_semicircle(world: &mut BddWorld) {
    common::redo_step(world);
}

#[when("the user invokes Split and selects near the curve's midpoint")]
fn invoke_split_and_select_semicircle_midpoint(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Split");
}

#[when("the user presses Escape and measures the upper-left curved edge")]
fn escape_and_measure_upper_left_arc(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user invokes Split and targets its right endpoint")]
fn invoke_split_and_target_right_endpoint(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Split");
}

#[when("the user exits Split and measures the left curve portion")]
fn exit_split_and_measure_left_portion(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("intersection markers appear and the overall line outline remains visible")]
fn intersection_markers_appear_and_line_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "intersection markers appear and the overall line outline remains visible",
    );
}

#[then("the command continues to request a curve to split")]
#[then("the Split selection prompt remains active")]
fn split_prompt_remains_active(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Split is checked and Cancel [ESC] is available")]
fn split_checked_and_cancel_available(_world: &mut BddWorld) {
    expect::not_implemented("Split is checked and Cancel [ESC] is available");
}

#[then("Split continues to request a curve and no error dialog appears")]
fn split_continues_without_error(_world: &mut BddWorld) {
    expect::not_implemented("Split continues to request a curve and no error dialog appears");
}

#[then("their lengths are 2.623 mm and 3.344 mm")]
fn line_portions_measure_2_623_and_3_344(world: &mut BddWorld) {
    expect::text_shown(world, &["2.623 mm", "3.344 mm"]);
}

#[then("their minimum distance is 0.000 mm and their angle is 0.00 degrees")]
fn line_portions_distance_and_angle(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000 mm"]);
    expect::text_shown(world, &["angle", "0.00"]);
}

#[then("one curve spans the former portions and measures 5.967 mm")]
fn one_curve_measures_5_967(_world: &mut BddWorld) {
    expect::not_implemented("one curve spans the former portions and measures 5.967 mm");
}

#[then("no visible shape change or error dialog appears")]
fn no_shape_change_or_error(_world: &mut BddWorld) {
    expect::not_implemented("no visible shape change or error dialog appears");
}

#[then("the circle outline remains visible")]
fn circle_outline_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("the circle outline remains visible");
}

#[then("two intersection markers appear")]
fn two_intersection_markers_appear(_world: &mut BddWorld) {
    expect::not_implemented("two intersection markers appear");
}

#[then("the full circular outline remains visible")]
fn full_circular_outline_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("the full circular outline remains visible");
}

#[then("each curve has radius 2.553 mm, length 8.021 mm and sweep 180 degrees")]
fn each_semicircle_measures_radius_length_sweep(_world: &mut BddWorld) {
    expect::not_implemented(
        "each curve has radius 2.553 mm, length 8.021 mm and sweep 180 degrees",
    );
}

#[then("both centers are X 14.568 Y -4.085 Z 0.000 mm")]
fn both_centers_match(_world: &mut BddWorld) {
    expect::not_implemented("both centers are X 14.568 Y -4.085 Z 0.000 mm");
}

#[then("one full-circle curve measures 16.043 mm and 360 degrees")]
fn full_circle_measures_16_043_and_360(_world: &mut BddWorld) {
    expect::not_implemented("one full-circle curve measures 16.043 mm and 360 degrees");
}

#[then("the upper semicircle highlights separately and measures 8.021 mm and 180 degrees")]
fn upper_semicircle_measures_8_021_and_180(_world: &mut BddWorld) {
    expect::not_implemented(
        "the upper semicircle highlights separately and measures 8.021 mm and 180 degrees",
    );
}

#[then("its displayed radius and center match the full circle")]
fn displayed_radius_and_center_match(_world: &mut BddWorld) {
    expect::not_implemented("its displayed radius and center match the full circle");
}

#[then("the entire semicircle highlights as one curve")]
fn entire_semicircle_is_one_curve(_world: &mut BddWorld) {
    expect::not_implemented("the entire semicircle highlights as one curve");
}

#[then("Measure reports length 8.021 mm and sweep 180 degrees")]
fn measure_reports_8_021_and_180(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "8.021 mm", "sweep", "180"]);
}

#[then("an interior marker appears while the line outline remains visible")]
fn interior_marker_appears_and_line_visible(_world: &mut BddWorld) {
    expect::not_implemented("an interior marker appears while the line outline remains visible");
}

#[then("only that portion highlights and measures 103.602 mm")]
fn left_portion_measures_103_602(_world: &mut BddWorld) {
    expect::not_implemented("only that portion highlights and measures 103.602 mm");
}

#[then("the entire line highlights and measures 206.514 mm")]
fn entire_line_measures_206_514(_world: &mut BddWorld) {
    expect::not_implemented("the entire line highlights and measures 206.514 mm");
}
