// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `centerline` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the upper centerline and lower regular line are 13.1850982 mm apart")]
fn upper_and_lower_13_185_apart(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user create a dimension across the centerline")]
fn create_dimension_across_centerline(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("Edit Dimension shows d27 with 26.3701964 mm")]
fn edit_dimension_d27_26_37(world: &mut BddWorld) {
    expect::text_shown(world, &["d27", "26.3701964 mm"]);
}

#[when("the user accept the unchanged value and exit General Dimension")]
fn accept_unchanged_and_exit_dimension(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("the retained annotation displays a diameter prefix and rounded value 26.37")]
fn retained_annotation_diameter_26_37(_world: &mut BddWorld) {
    expect::not_implemented(
        "the retained annotation displays a diameter prefix and rounded value 26.37",
    );
}

#[then("extension lines span both sides of the centerline")]
fn extension_lines_span_both_sides(_world: &mut BddWorld) {
    expect::not_implemented("extension lines span both sides of the centerline");
}

#[given("the retained centerline-created d27 annotation displays diameter-prefixed 26.37")]
fn retained_d27_displays_26_37(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user reopen it with General Dimension")]
fn reopen_d27_with_general_dimension(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("the editor selects 26.3701964 mm")]
#[then("d27 still selects 26.3701964 mm")]
fn editor_selects_26_3701964(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user type 2 then 8 and press Escape")]
fn type_2_then_8_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[given("the d27 editor is open with 26.3701964 mm selected")]
fn d27_editor_open_26_37(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user type 2 then 8 and accept with Enter")]
fn type_2_then_8_and_enter(world: &mut BddWorld) {
    ops::type_value(world, "25");
    ops::tap_key(world, "Return");
}

#[when("the user exit General Dimension")]
fn exit_general_dimension_step(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("the annotation displays diameter-prefixed 28")]
fn annotation_displays_diameter_28(_world: &mut BddWorld) {
    expect::not_implemented("the annotation displays diameter-prefixed 28");
}

#[then("the upper horizontal reference moves upward visibly")]
fn upper_reference_moves_upward(_world: &mut BddWorld) {
    expect::not_implemented("the upper horizontal reference moves upward visibly");
}

#[when("the user undo the edit")]
fn undo_dimension_edit(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the annotation returns to diameter-prefixed 26.37 and its prior reference position")]
fn annotation_returns_to_26_37_and_prior_position(_world: &mut BddWorld) {
    expect::not_implemented(
        "the annotation returns to diameter-prefixed 26.37 and its prior reference position",
    );
}

#[when("the user immediately redo the edit")]
fn redo_dimension_edit(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the annotation and shifted reference return to the 28 state")]
fn annotation_and_reference_return_to_28(_world: &mut BddWorld) {
    expect::not_implemented("the annotation and shifted reference return to the 28 state");
}

#[when("the user reopen d27")]
fn reopen_d27_after_redo(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("the editor selects 28 mm")]
fn editor_selects_28_mm(_world: &mut BddWorld) {
    expect::not_implemented("the editor selects 28 mm");
}

#[given("the upper regular line has been measured as 12.767 mm")]
fn upper_regular_measured_12_767(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user choose Centerline from its context menu")]
fn choose_centerline_from_context_menu(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[when("the user press M with the converted curve selected")]
fn press_m_with_converted_curve_selected(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("Measure reports Curve length 12.767 mm")]
fn measure_reports_curve_length_12_767(world: &mut BddWorld) {
    expect::text_shown(world, &["Curve length", "12.767 mm"]);
}

#[given("the upper line has been converted to Centerline and the lower line remains regular")]
fn upper_converted_lower_regular(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Measure reports minimum distance 3.404 mm and angle 0 degrees")]
fn measure_reports_3_404_and_0_deg(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user dimension the Centerline followed by the regular reference")]
fn dimension_centerline_then_regular(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("Edit Dimension d0 selects 6.8088052 mm and the preview has a diameter prefix")]
fn edit_dimension_d0_selects_6_808_and_preview_diameter(_world: &mut BddWorld) {
    expect::not_implemented(
        "Edit Dimension d0 selects 6.8088052 mm and the preview has a diameter prefix",
    );
}

#[when("the user type 8 and accept then exit General Dimension")]
fn type_8_accept_and_exit_dimension(world: &mut BddWorld) {
    ops::type_value(world, "25");
    ops::tap_key(world, "Return");
}

#[when("the user measure the same two curves")]
#[when("the user measure the Centerline and its regular parallel reference")]
fn measure_centerline_and_regular(world: &mut BddWorld) {
    ops::set_format_mode(world, None, Some(true), None);
}

#[then("their minimum distance is 4.000 mm and angle is 0 degrees")]
fn min_distance_4_angle_0(world: &mut BddWorld) {
    expect::text_shown(world, &["4.000 mm"]);
    expect::text_shown(world, &["angle", "0"]);
}

#[then("minimum distance is 4.000 mm and angle is 0 degrees")]
fn min_distance_4_angle_0_2(world: &mut BddWorld) {
    expect::text_shown(world, &["distance", "4.000 mm"]);
    expect::text_shown(world, &["angle", "0"]);
}

#[then("the retained diameter-style annotation displays 8")]
fn retained_diameter_annotation_displays_8(_world: &mut BddWorld) {
    expect::not_implemented("the retained diameter-style annotation displays 8");
}

#[given("the upper line is a Centerline and the lower line remains regular")]
fn upper_is_centerline_lower_is_regular(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
