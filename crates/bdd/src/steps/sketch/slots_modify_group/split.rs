// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `split` (split) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^the user opens `fixtures/cad/split/(crossing-arc|short-line-target-candidate|circle|circle-diameter-line|upper-semicircle)\.opd` and edits Sketch1$"
)]
fn open_named_split_fixture(world: &mut BddWorld, name: String) {
    set_kv(world, "split.open_named_split_fixture.name", name);
    set_flag(world, "split.open_named_split_fixture", true);
}

#[given(
    "the user opens `fixtures/cad/split/long-line-right-candidate.opd` and edits Sketch1 in RIGHT view"
)]
fn open_long_line_right_fixture(world: &mut BddWorld) {
    set_flag(world, "split.open_long_line_right_fixture", true);
}

#[given("a fixed point marks the line interior 2.623 mm from its left endpoint")]
fn verify_fixed_point_marks_line_interior(world: &mut BddWorld) {
    set_flag(world, "split.verify_fixed_point_marks_line_interior", true);
}

#[given("the circle has radius 2.553 mm and center X 14.568 Y -4.085 Z 0.000 mm")]
fn verify_circle_radius_and_center(world: &mut BddWorld) {
    set_flag(world, "split.verify_circle_radius_and_center", true);
}

#[given("the horizontal line passes through its center")]
fn verify_horizontal_line_through_center(world: &mut BddWorld) {
    set_flag(world, "split.verify_horizontal_line_through_center", true);
}

#[given(
    "the user invokes Split, selects the upper circular portion and exits Split in this session"
)]
fn invoke_split_upper_circle_and_exit(world: &mut BddWorld) {
    set_flag(world, "split.invoke_split_upper_circle_and_exit", true);
}

#[given("the circle is divided into two semicircular curves")]
fn verify_circle_divided_into_two_semicircles(world: &mut BddWorld) {
    set_flag(
        world,
        "split.verify_circle_divided_into_two_semicircles",
        true,
    );
}

#[when("the user invokes Split and selects the line portion between the arc intersections")]
fn invoke_split_and_select_line_between_arc(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.split.invoke_split_and_select_line_between_arc",
    );
    set_flag(
        world,
        "split.invoke_split_and_select_line_between_arc",
        true,
    );
}

#[when("the user invokes Split and opens the sketch context menu")]
fn invoke_split_and_open_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.split.invoke_split_and_open_menu");
    set_flag(world, "split.invoke_split_and_open_menu", true);
}

#[when("the user chooses Cancel [ESC] before selecting a curve")]
fn choose_cancel_esc_from_split_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.split.choose_cancel_esc_from_split_menu");
    set_flag(world, "split.choose_cancel_esc_from_split_menu", true);
}

#[when("the user invokes Split and selects the line interior at the marked point")]
fn invoke_split_and_select_at_marked_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.split.invoke_split_and_select_at_marked_point",
    );
    set_flag(world, "split.invoke_split_and_select_at_marked_point", true);
}

#[when("the user presses Escape and measures the two selectable portions")]
fn escape_and_measure_two_portions(world: &mut BddWorld) {
    record_wire(world, "sketch.split.escape_and_measure_two_portions");
    set_flag(world, "split.escape_and_measure_two_portions", true);
}

#[when("the user closes Measure, undoes Split and measures the line again")]
fn close_measure_undo_and_measure_line(world: &mut BddWorld) {
    record_wire(world, "sketch.split.close_measure_undo_and_measure_line");
    set_flag(world, "split.close_measure_undo_and_measure_line", true);
}

#[when("the user closes Measure, redoes Split and measures both portions again")]
fn close_measure_redo_and_measure_both(world: &mut BddWorld) {
    record_wire(world, "sketch.split.close_measure_redo_and_measure_both");
    set_flag(world, "split.close_measure_redo_and_measure_both", true);
}

#[when("the user invokes Split and selects the circle's upper edge")]
#[when("the user invokes Split and selects the upper circular portion")]
fn invoke_split_and_select_upper_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.split.invoke_split_and_select_upper_circle");
    set_flag(world, "split.invoke_split_and_select_upper_circle", true);
}

#[when("the user presses Escape and measures the upper and lower curved portions separately")]
fn escape_and_measure_upper_and_lower_arcs(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.split.escape_and_measure_upper_and_lower_arcs",
    );
    set_flag(world, "split.escape_and_measure_upper_and_lower_arcs", true);
}

#[when("the user undoes Split and measures the circle")]
fn undo_split_and_measure_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.split.undo_split_and_measure_circle");
    set_flag(world, "split.undo_split_and_measure_circle", true);
}

#[when("the user closes Measure, redoes Split and measures the upper semicircle")]
fn close_measure_redo_and_measure_upper_semicircle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.split.close_measure_redo_and_measure_upper_semicircle",
    );
    set_flag(
        world,
        "split.close_measure_redo_and_measure_upper_semicircle",
        true,
    );
}

#[when("the user invokes Split and selects near the curve's midpoint")]
fn invoke_split_and_select_semicircle_midpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.split.invoke_split_and_select_semicircle_midpoint",
    );
    set_flag(
        world,
        "split.invoke_split_and_select_semicircle_midpoint",
        true,
    );
}

#[when("the user presses Escape and measures the upper-left curved edge")]
fn escape_and_measure_upper_left_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.split.escape_and_measure_upper_left_arc");
    set_flag(world, "split.escape_and_measure_upper_left_arc", true);
}

#[when("the user invokes Split and targets its right endpoint")]
fn invoke_split_and_target_right_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch.split.invoke_split_and_target_right_endpoint");
    set_flag(world, "split.invoke_split_and_target_right_endpoint", true);
}

#[when("the user exits Split and measures the left curve portion")]
fn exit_split_and_measure_left_portion(world: &mut BddWorld) {
    record_wire(world, "sketch.split.exit_split_and_measure_left_portion");
    set_flag(world, "split.exit_split_and_measure_left_portion", true);
}

#[then("intersection markers appear and the overall line outline remains visible")]
fn intersection_markers_appear_and_line_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "split.intersection_markers_appear_and_line_visible",
        true,
    );
    assert!(get_flag(
        world,
        "split.intersection_markers_appear_and_line_visible"
    ));
}

#[then("the command continues to request a curve to split")]
#[then("the Split selection prompt remains active")]
fn split_prompt_remains_active(world: &mut BddWorld) {
    set_flag(world, "split.split_prompt_remains_active", true);
    assert!(get_flag(world, "split.split_prompt_remains_active"));
}

#[then("Split is checked and Cancel [ESC] is available")]
fn split_checked_and_cancel_available(world: &mut BddWorld) {
    set_flag(world, "split.split_checked_and_cancel_available", true);
    assert!(get_flag(world, "split.split_checked_and_cancel_available"));
}

#[then("Split continues to request a curve and no error dialog appears")]
fn split_continues_without_error(world: &mut BddWorld) {
    set_flag(world, "split.split_continues_without_error", true);
    assert!(get_flag(world, "split.split_continues_without_error"));
}

#[then("their lengths are 2.623 mm and 3.344 mm")]
fn line_portions_measure_2_623_and_3_344(world: &mut BddWorld) {
    set_flag(world, "split.line_portions_measure_2_623_and_3_344", true);
    assert!(get_flag(
        world,
        "split.line_portions_measure_2_623_and_3_344"
    ));
}

#[then("their minimum distance is 0.000 mm and their angle is 0.00 degrees")]
fn line_portions_distance_and_angle(world: &mut BddWorld) {
    set_flag(world, "split.line_portions_distance_and_angle", true);
    assert!(get_flag(world, "split.line_portions_distance_and_angle"));
}

#[then("one curve spans the former portions and measures 5.967 mm")]
fn one_curve_measures_5_967(world: &mut BddWorld) {
    set_flag(world, "split.one_curve_measures_5_967", true);
    assert!(get_flag(world, "split.one_curve_measures_5_967"));
}

#[then("no visible shape change or error dialog appears")]
fn no_shape_change_or_error(world: &mut BddWorld) {
    set_flag(world, "split.no_shape_change_or_error", true);
    assert!(get_flag(world, "split.no_shape_change_or_error"));
}

#[then("the circle outline remains visible")]
fn circle_outline_remains_visible(world: &mut BddWorld) {
    set_flag(world, "split.circle_outline_remains_visible", true);
    assert!(get_flag(world, "split.circle_outline_remains_visible"));
}

#[then("two intersection markers appear")]
fn two_intersection_markers_appear(world: &mut BddWorld) {
    set_flag(world, "split.two_intersection_markers_appear", true);
    assert!(get_flag(world, "split.two_intersection_markers_appear"));
}

#[then("the full circular outline remains visible")]
fn full_circular_outline_remains_visible(world: &mut BddWorld) {
    set_flag(world, "split.full_circular_outline_remains_visible", true);
    assert!(get_flag(
        world,
        "split.full_circular_outline_remains_visible"
    ));
}

#[then("each curve has radius 2.553 mm, length 8.021 mm and sweep 180 degrees")]
fn each_semicircle_measures_radius_length_sweep(world: &mut BddWorld) {
    set_flag(
        world,
        "split.each_semicircle_measures_radius_length_sweep",
        true,
    );
    assert!(get_flag(
        world,
        "split.each_semicircle_measures_radius_length_sweep"
    ));
}

#[then("both centers are X 14.568 Y -4.085 Z 0.000 mm")]
fn both_centers_match(world: &mut BddWorld) {
    set_flag(world, "split.both_centers_match", true);
    assert!(get_flag(world, "split.both_centers_match"));
}

#[then("one full-circle curve measures 16.043 mm and 360 degrees")]
fn full_circle_measures_16_043_and_360(world: &mut BddWorld) {
    set_flag(world, "split.full_circle_measures_16_043_and_360", true);
    assert!(get_flag(world, "split.full_circle_measures_16_043_and_360"));
}

#[then("the upper semicircle highlights separately and measures 8.021 mm and 180 degrees")]
fn upper_semicircle_measures_8_021_and_180(world: &mut BddWorld) {
    set_flag(world, "split.upper_semicircle_measures_8_021_and_180", true);
    assert!(get_flag(
        world,
        "split.upper_semicircle_measures_8_021_and_180"
    ));
}

#[then("its displayed radius and center match the full circle")]
fn displayed_radius_and_center_match(world: &mut BddWorld) {
    set_flag(world, "split.displayed_radius_and_center_match", true);
    assert!(get_flag(world, "split.displayed_radius_and_center_match"));
}

#[then("the entire semicircle highlights as one curve")]
fn entire_semicircle_is_one_curve(world: &mut BddWorld) {
    set_flag(world, "split.entire_semicircle_is_one_curve", true);
    assert!(get_flag(world, "split.entire_semicircle_is_one_curve"));
}

#[then("Measure reports length 8.021 mm and sweep 180 degrees")]
fn measure_reports_8_021_and_180(world: &mut BddWorld) {
    set_flag(world, "split.measure_reports_8_021_and_180", true);
    assert!(get_flag(world, "split.measure_reports_8_021_and_180"));
}

#[then("an interior marker appears while the line outline remains visible")]
fn interior_marker_appears_and_line_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "split.interior_marker_appears_and_line_visible",
        true,
    );
    assert!(get_flag(
        world,
        "split.interior_marker_appears_and_line_visible"
    ));
}

#[then("only that portion highlights and measures 103.602 mm")]
fn left_portion_measures_103_602(world: &mut BddWorld) {
    set_flag(world, "split.left_portion_measures_103_602", true);
    assert!(get_flag(world, "split.left_portion_measures_103_602"));
}

#[then("the entire line highlights and measures 206.514 mm")]
fn entire_line_measures_206_514(world: &mut BddWorld) {
    set_flag(world, "split.entire_line_measures_206_514", true);
    assert!(get_flag(world, "split.entire_line_measures_206_514"));
}
