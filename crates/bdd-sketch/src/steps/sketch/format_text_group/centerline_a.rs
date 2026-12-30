// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `centerline` (#4306).

use super::super::{
    dimensions_group::{annotation, line_tool, round_tool},
    measure_tool,
};
use super::centerline_b::{CENTERLINE, LOWER, UPPER, size_is_diameter};
use super::{curve_format, ops};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// Select the centerline and then the regular line in General Dimension, and place the size.
pub(super) fn dimension_pair(world: &mut BddWorld) {
    let pair = [UPPER, LOWER].map(|number| line_tool::curve(world, number));
    line_tool::select(world, &pair);
    annotation::place_text(world);
}

/// Select both lines in Measure.
pub(super) fn measure_pair(world: &mut BddWorld) {
    let pair = [UPPER, LOWER].map(|number| line_tool::curve(world, number));
    measure_tool::select(world, &pair);
}

/// Measure tells that the lines are parallel with the distance `millimetres`.
pub(super) fn pair_measures(world: &BddWorld, millimetres: &str) {
    let distance = format!("Minimum Distance {millimetres} mm");
    measure_tool::reports(world, &[&distance, "Angle 0.00 deg"]);
}

fn gap_is(world: &mut BddWorld, millimetres: &str) {
    measure_pair(world);
    pair_measures(world, millimetres);
    measure_tool::close(world);
}

fn pair_is_formatted(world: &mut BddWorld) {
    curve_format::line_is_broken(world, UPPER, true);
    curve_format::line_is_broken(world, LOWER, false);
}

/// The upper line is level, `millimetres` above the origin.
fn upper_is_at(world: &BddWorld, millimetres: f64) {
    let heights = line_tool::ends(world, UPPER).map(|end| end[1] * 10.0);
    let is_there = |height: f64| (height - millimetres).abs() < 0.0006;
    assert!(
        heights.into_iter().all(is_there),
        "upper line: expected height {millimetres} mm, got {heights:?}"
    );
}

#[given("the upper centerline and lower regular line are 13.1850982 mm apart")]
fn upper_and_lower_13_185_apart(world: &mut BddWorld) {
    gap_is(world, "13.185");
}

#[when("the user create a dimension across the centerline")]
fn create_dimension_across_centerline(world: &mut BddWorld) {
    dimension_pair(world);
}

#[then("Edit Dimension shows d27 with 26.3701964 mm")]
fn edit_dimension_d27_26_37(world: &mut BddWorld) {
    expect::text_shown(world, &["d27", "26.3701964 mm"]);
}

#[when("the user accept the unchanged value and exit General Dimension")]
fn accept_unchanged_and_exit_dimension(world: &mut BddWorld) {
    line_tool::accept(world);
}

#[then("the retained annotation displays a diameter prefix and rounded value 26.37")]
fn retained_annotation_diameter_26_37(world: &mut BddWorld) {
    annotation::shown(world, &["26.37"]);
    size_is_diameter(world);
}

#[then("extension lines span both sides of the centerline")]
fn extension_lines_span_both_sides(world: &mut BddWorld) {
    size_is_diameter(world);
}

#[given("the retained centerline-created d27 annotation displays diameter-prefixed 26.37")]
fn retained_d27_displays_26_37(world: &mut BddWorld) {
    annotation::note_text(world, "26.37");
    size_is_diameter(world);
}

#[when("the user reopen it with General Dimension")]
fn reopen_d27_with_general_dimension(world: &mut BddWorld) {
    round_tool::reopen(world, "26.37");
}

#[then("the editor selects 26.3701964 mm")]
#[then("d27 still selects 26.3701964 mm")]
fn editor_selects_26_3701964(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d27", "26.3701964 mm");
}

#[when("the user type 2 then 8 and press Escape")]
fn type_2_then_8_and_escape(world: &mut BddWorld) {
    round_tool::type_keys(world, "28");
    annotation::escape(world, 1);
    round_tool::leave(world);
}

#[given("the d27 editor is open with 26.3701964 mm selected")]
fn d27_editor_open_26_37(world: &mut BddWorld) {
    annotation::note_shape(world);
    round_tool::reopen(world, "26.37");
    round_tool::editor_holds(world, "d27", "26.3701964 mm");
}

#[when("the user type 2 then 8 and accept with Enter")]
fn type_2_then_8_and_enter(world: &mut BddWorld) {
    annotation::type_value(world, "28");
}

#[when("the user exit General Dimension")]
fn exit_general_dimension_step(world: &mut BddWorld) {
    round_tool::leave(world);
}

#[then("the annotation displays diameter-prefixed 28")]
fn annotation_displays_diameter_28(world: &mut BddWorld) {
    annotation::shown(world, &["28"]);
    size_is_diameter(world);
}

#[then("the upper horizontal reference moves upward visibly")]
fn upper_reference_moves_upward(world: &mut BddWorld) {
    upper_is_at(world, 14.0);
}

#[when("the user undo the edit")]
fn undo_dimension_edit(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the annotation returns to diameter-prefixed 26.37 and its prior reference position")]
fn annotation_returns_to_26_37_and_prior_position(world: &mut BddWorld) {
    annotation::shown(world, &["26.37"]);
    annotation::shape_unmoved(world);
}

#[when("the user immediately redo the edit")]
fn redo_dimension_edit(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the annotation and shifted reference return to the 28 state")]
fn annotation_and_reference_return_to_28(world: &mut BddWorld) {
    annotation::shown(world, &["28"]);
    upper_is_at(world, 14.0);
}

#[when("the user reopen d27")]
fn reopen_d27_after_redo(world: &mut BddWorld) {
    round_tool::reopen(world, "28");
}

#[then("the editor selects 28 mm")]
fn editor_selects_28_mm(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d27", "28 mm");
}

#[given("the upper regular line has been measured as 12.767 mm")]
fn upper_regular_measured_12_767(world: &mut BddWorld) {
    let upper = line_tool::curve(world, UPPER);
    measure_tool::select(world, &[upper]);
    measure_reports_curve_length_12_767(world);
    measure_tool::close(world);
}

#[when("the user choose Centerline from its context menu")]
fn choose_centerline_from_context_menu(world: &mut BddWorld) {
    let upper = line_tool::curve(world, UPPER);
    curve_format::open_menu(world, upper);
    curve_format::choose_row(world, CENTERLINE);
}

#[when("the user press M with the converted curve selected")]
fn press_m_with_converted_curve_selected(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    let upper = line_tool::curve(world, UPPER);
    measure_tool::select(world, &[upper]);
}

#[then("Measure reports Curve length 12.767 mm")]
fn measure_reports_curve_length_12_767(world: &mut BddWorld) {
    measure_tool::reports(world, &["Selection 1: Curve", "Length 12.767 mm"]);
}

#[given("the upper line has been converted to Centerline and the lower line remains regular")]
fn upper_converted_lower_regular(world: &mut BddWorld) {
    let upper = line_tool::curve(world, UPPER);
    curve_format::apply_and_clear(world, upper, CENTERLINE);
    pair_is_formatted(world);
}

#[given("Measure reports minimum distance 3.404 mm and angle 0 degrees")]
fn measure_reports_3_404_and_0_deg(world: &mut BddWorld) {
    gap_is(world, "3.404");
}

#[when("the user dimension the Centerline followed by the regular reference")]
fn dimension_centerline_then_regular(world: &mut BddWorld) {
    dimension_pair(world);
}

#[then("Edit Dimension d0 selects 6.8088052 mm and the preview has a diameter prefix")]
fn edit_dimension_d0_selects_6_808_and_preview_diameter(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d0", "6.8088052 mm");
    size_is_diameter(world);
}

#[when("the user type 8 and accept then exit General Dimension")]
fn type_8_accept_and_exit_dimension(world: &mut BddWorld) {
    annotation::type_value(world, "8");
    round_tool::leave(world);
}

#[when("the user measure the same two curves")]
#[when("the user measure the Centerline and its regular parallel reference")]
fn measure_centerline_and_regular(world: &mut BddWorld) {
    round_tool::leave(world);
    measure_pair(world);
}

#[then("their minimum distance is 4.000 mm and angle is 0 degrees")]
fn min_distance_4_angle_0(world: &mut BddWorld) {
    pair_measures(world, "4.000");
}

#[then("minimum distance is 4.000 mm and angle is 0 degrees")]
fn min_distance_4_angle_0_2(world: &mut BddWorld) {
    pair_measures(world, "4.000");
}

#[then("the retained diameter-style annotation displays 8")]
fn retained_diameter_annotation_displays_8(world: &mut BddWorld) {
    annotation::shown(world, &["8"]);
    size_is_diameter(world);
}

#[given("the upper line is a Centerline and the lower line remains regular")]
fn upper_is_centerline_lower_is_regular(world: &mut BddWorld) {
    pair_is_formatted(world);
}
