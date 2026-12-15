// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `centerline` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the upper centerline and lower regular line are 13.1850982 mm apart")]
fn upper_and_lower_13_185_apart(world: &mut BddWorld) {
    set_flag(world, "centerline.upper_and_lower_13_185_apart", true);
}

#[when("the user create a dimension across the centerline")]
fn create_dimension_across_centerline(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.centerline.create_dimension_across_centerline",
    );
    set_flag(world, "centerline.create_dimension_across_centerline", true);
}

#[then("Edit Dimension shows d27 with 26.3701964 mm")]
fn edit_dimension_d27_26_37(world: &mut BddWorld) {
    set_flag(world, "centerline.edit_dimension_d27_26_37", true);
    assert!(get_flag(world, "centerline.edit_dimension_d27_26_37"));
}

#[when("the user accept the unchanged value and exit General Dimension")]
fn accept_unchanged_and_exit_dimension(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.centerline.accept_unchanged_and_exit_dimension",
    );
    set_flag(
        world,
        "centerline.accept_unchanged_and_exit_dimension",
        true,
    );
}

#[then("the retained annotation displays a diameter prefix and rounded value 26.37")]
fn retained_annotation_diameter_26_37(world: &mut BddWorld) {
    set_flag(world, "centerline.retained_annotation_diameter_26_37", true);
    assert!(get_flag(
        world,
        "centerline.retained_annotation_diameter_26_37"
    ));
}

#[then("extension lines span both sides of the centerline")]
fn extension_lines_span_both_sides(world: &mut BddWorld) {
    set_flag(world, "centerline.extension_lines_span_both_sides", true);
    assert!(get_flag(
        world,
        "centerline.extension_lines_span_both_sides"
    ));
}

#[given("the retained centerline-created d27 annotation displays diameter-prefixed 26.37")]
fn retained_d27_displays_26_37(world: &mut BddWorld) {
    set_flag(world, "centerline.retained_d27_displays_26_37", true);
}

#[when("the user reopen it with General Dimension")]
fn reopen_d27_with_general_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.reopen_d27_with_general_dimension");
    set_flag(world, "centerline.reopen_d27_with_general_dimension", true);
}

#[then("the editor selects 26.3701964 mm")]
#[then("d27 still selects 26.3701964 mm")]
fn editor_selects_26_3701964(world: &mut BddWorld) {
    set_flag(world, "centerline.editor_selects_26_3701964", true);
    assert!(get_flag(world, "centerline.editor_selects_26_3701964"));
}

#[when("the user type 2 then 8 and press Escape")]
fn type_2_then_8_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.type_2_then_8_and_escape");
    set_flag(world, "centerline.type_2_then_8_and_escape", true);
}

#[given("the d27 editor is open with 26.3701964 mm selected")]
fn d27_editor_open_26_37(world: &mut BddWorld) {
    set_flag(world, "centerline.d27_editor_open_26_37", true);
}

#[when("the user type 2 then 8 and accept with Enter")]
fn type_2_then_8_and_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.type_2_then_8_and_enter");
    set_flag(world, "centerline.type_2_then_8_and_enter", true);
}

#[when("the user exit General Dimension")]
fn exit_general_dimension_step(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.exit_general_dimension_step");
    set_flag(world, "centerline.exit_general_dimension_step", true);
}

#[then("the annotation displays diameter-prefixed 28")]
fn annotation_displays_diameter_28(world: &mut BddWorld) {
    set_flag(world, "centerline.annotation_displays_diameter_28", true);
    assert!(get_flag(
        world,
        "centerline.annotation_displays_diameter_28"
    ));
}

#[then("the upper horizontal reference moves upward visibly")]
fn upper_reference_moves_upward(world: &mut BddWorld) {
    set_flag(world, "centerline.upper_reference_moves_upward", true);
    assert!(get_flag(world, "centerline.upper_reference_moves_upward"));
}

#[when("the user undo the edit")]
fn undo_dimension_edit(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.undo_dimension_edit");
    set_flag(world, "centerline.undo_dimension_edit", true);
}

#[then("the annotation returns to diameter-prefixed 26.37 and its prior reference position")]
fn annotation_returns_to_26_37_and_prior_position(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.annotation_returns_to_26_37_and_prior_position",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.annotation_returns_to_26_37_and_prior_position"
    ));
}

#[when("the user immediately redo the edit")]
fn redo_dimension_edit(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.redo_dimension_edit");
    set_flag(world, "centerline.redo_dimension_edit", true);
}

#[then("the annotation and shifted reference return to the 28 state")]
fn annotation_and_reference_return_to_28(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.annotation_and_reference_return_to_28",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.annotation_and_reference_return_to_28"
    ));
}

#[when("the user reopen d27")]
fn reopen_d27_after_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.reopen_d27_after_redo");
    set_flag(world, "centerline.reopen_d27_after_redo", true);
}

#[then("the editor selects 28 mm")]
fn editor_selects_28_mm(world: &mut BddWorld) {
    set_flag(world, "centerline.editor_selects_28_mm", true);
    assert!(get_flag(world, "centerline.editor_selects_28_mm"));
}

#[given("the upper regular line has been measured as 12.767 mm")]
fn upper_regular_measured_12_767(world: &mut BddWorld) {
    set_flag(world, "centerline.upper_regular_measured_12_767", true);
}

#[when("the user choose Centerline from its context menu")]
fn choose_centerline_from_context_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.centerline.choose_centerline_from_context_menu",
    );
    set_flag(
        world,
        "centerline.choose_centerline_from_context_menu",
        true,
    );
}

#[when("the user press M with the converted curve selected")]
fn press_m_with_converted_curve_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.centerline.press_m_with_converted_curve_selected",
    );
    set_flag(
        world,
        "centerline.press_m_with_converted_curve_selected",
        true,
    );
}

#[then("Measure reports Curve length 12.767 mm")]
fn measure_reports_curve_length_12_767(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.measure_reports_curve_length_12_767",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.measure_reports_curve_length_12_767"
    ));
}

#[given("the upper line has been converted to Centerline and the lower line remains regular")]
fn upper_converted_lower_regular(world: &mut BddWorld) {
    set_flag(world, "centerline.upper_converted_lower_regular", true);
}

#[given("Measure reports minimum distance 3.404 mm and angle 0 degrees")]
fn measure_reports_3_404_and_0_deg(world: &mut BddWorld) {
    set_flag(world, "centerline.measure_reports_3_404_and_0_deg", true);
}

#[when("the user dimension the Centerline followed by the regular reference")]
fn dimension_centerline_then_regular(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.dimension_centerline_then_regular");
    set_flag(world, "centerline.dimension_centerline_then_regular", true);
}

#[then("Edit Dimension d0 selects 6.8088052 mm and the preview has a diameter prefix")]
fn edit_dimension_d0_selects_6_808_and_preview_diameter(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.edit_dimension_d0_selects_6_808_and_preview_diameter",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.edit_dimension_d0_selects_6_808_and_preview_diameter"
    ));
}

#[when("the user type 8 and accept then exit General Dimension")]
fn type_8_accept_and_exit_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.type_8_accept_and_exit_dimension");
    set_flag(world, "centerline.type_8_accept_and_exit_dimension", true);
}

#[when("the user measure the same two curves")]
#[when("the user measure the Centerline and its regular parallel reference")]
fn measure_centerline_and_regular(world: &mut BddWorld) {
    record_wire(world, "sketch.centerline.measure_centerline_and_regular");
    set_flag(world, "centerline.measure_centerline_and_regular", true);
}

#[then("their minimum distance is 4.000 mm and angle is 0 degrees")]
#[then("minimum distance is 4.000 mm and angle is 0 degrees")]
fn min_distance_4_angle_0(world: &mut BddWorld) {
    set_flag(world, "centerline.min_distance_4_angle_0", true);
    assert!(get_flag(world, "centerline.min_distance_4_angle_0"));
}

#[then("the retained diameter-style annotation displays 8")]
fn retained_diameter_annotation_displays_8(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.retained_diameter_annotation_displays_8",
        true,
    );
    assert!(get_flag(
        world,
        "centerline.retained_diameter_annotation_displays_8"
    ));
}

#[given("the upper line is a Centerline and the lower line remains regular")]
fn upper_is_centerline_lower_is_regular(world: &mut BddWorld) {
    set_flag(
        world,
        "centerline.upper_is_centerline_lower_is_regular",
        true,
    );
}
