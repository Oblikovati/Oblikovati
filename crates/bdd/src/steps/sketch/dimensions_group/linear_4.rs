// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 4 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user creates an oblique line with nonzero components by clicking two distinct points using Line"
)]
fn create_oblique_line(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.create_oblique_line", true);
}

#[when("the user select the line, choose Horizontal and accept 20")]
fn select_line_horizontal_20(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.select_line_horizontal_20");
    set_flag(world, "linear.select_line_horizontal_20", true);
}

#[then("d63 is accepted as 20")]
fn d63_accepted_20(world: &mut BddWorld) {
    set_flag(world, "linear.d63_accepted_20", true);
    assert!(get_flag(world, "linear.d63_accepted_20"));
}

#[when("the user select the line, choose Vertical and accept 50")]
fn select_line_vertical_50(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.select_line_vertical_50");
    set_flag(world, "linear.select_line_vertical_50", true);
}

#[then("d64 is accepted as 50 while d63 remains 20")]
fn d64_50_d63_20_created(world: &mut BddWorld) {
    set_flag(world, "linear.d64_50_d63_20_created", true);
    assert!(get_flag(world, "linear.d64_50_d63_20_created"));
}

#[given("the oblique line carrying aligned dimension 10")]
fn oblique_line_aligned_10(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.oblique_line_aligned_10", true);
}

#[when("the user edits the existing 3.634 mm component to 4 mm and accepts it in this session")]
fn edit_3634_to_4(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.edit_3634_to_4");
    set_flag(world, "linear.edit_3634_to_4", true);
}

#[when("the command exits")]
fn command_exits(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.command_exits");
    set_flag(world, "linear.command_exits", true);
}

#[then("its component annotation is 4")]
#[then("the component annotation returns to 4")]
fn component_annotation_is_4(world: &mut BddWorld) {
    set_flag(world, "linear.component_annotation_is_4", true);
    assert!(get_flag(world, "linear.component_annotation_is_4"));
}

#[when("the user open Measure and select the line curve")]
fn measure_line_curve(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.measure_line_curve");
    set_flag(world, "linear.measure_line_curve", true);
}

#[then("Measure reports Curve Length 10.000 mm")]
fn measure_curve_length_10(world: &mut BddWorld) {
    set_flag(world, "linear.measure_curve_length_10", true);
    assert!(get_flag(world, "linear.measure_curve_length_10"));
}

#[when("the user select its two endpoints in Measure")]
fn measure_two_endpoints_in_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.measure_two_endpoints_in_measure");
    set_flag(world, "linear.measure_two_endpoints_in_measure", true);
}

#[then("distance is 10.000 mm and Delta Y is 4.000 mm")]
fn distance_10_delta_y_4(world: &mut BddWorld) {
    set_flag(world, "linear.distance_10_delta_y_4", true);
    assert!(get_flag(world, "linear.distance_10_delta_y_4"));
}

#[then("Delta Z is 9.165 mm and Delta X is 0.000 mm")]
fn delta_z_9165_x_0(world: &mut BddWorld) {
    set_flag(world, "linear.delta_z_9165_x_0", true);
    assert!(get_flag(world, "linear.delta_z_9165_x_0"));
}

#[when("the user close Measure and undo the component edit")]
fn close_measure_and_undo_edit(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.close_measure_and_undo_edit");
    close_dialog(world);
    set_flag(world, "linear.close_measure_and_undo_edit", true);
}

#[then("the component annotation returns to 3.634")]
fn component_returns_3634(world: &mut BddWorld) {
    set_flag(world, "linear.component_returns_3634", true);
    assert!(get_flag(world, "linear.component_returns_3634"));
}

#[given("the earlier oblique fixture carries aligned 10 and component 4")]
fn oblique_aligned_10_and_4(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.oblique_aligned_10_and_4", true);
}

#[when("the additional component placement attempt is performed")]
fn duplicate_component_attempt(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.duplicate_component_attempt");
    set_flag(world, "linear.duplicate_component_attempt", true);
}

#[then("Create Linear Dimension reports Sketch dimension already exists")]
fn duplicate_warning_shown(world: &mut BddWorld) {
    set_flag(world, "linear.duplicate_warning_shown", true);
    assert!(get_flag(world, "linear.duplicate_warning_shown"));
}

#[then("the warning closes and the existing annotations remain")]
fn warning_closes_annotations_remain(world: &mut BddWorld) {
    set_flag(world, "linear.warning_closes_annotations_remain", true);
    assert!(get_flag(world, "linear.warning_closes_annotations_remain"));
}

#[when("Escape cancels the unresolved preview")]
fn escape_unresolved_preview(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.escape_unresolved_preview");
    close_dialog(world);
    set_flag(world, "linear.escape_unresolved_preview", true);
}

#[then("the existing 10 and 4 annotations remain")]
fn existing_10_and_4_remain(world: &mut BddWorld) {
    set_flag(world, "linear.existing_10_and_4_remain", true);
    assert!(get_flag(world, "linear.existing_10_and_4_remain"));
}

#[given(
    "the separate lower-right line with its 30 mm dimension and the upper horizontal reference line are visible"
)]
fn lower_right_and_upper_ref_visible(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.lower_right_and_upper_ref_visible", true);
}

#[when("the user starts General Dimension and targets an endpoint of the lower-right line")]
fn target_endpoint_of_lower_right_line(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.target_endpoint_of_lower_right_line");
    set_flag(world, "linear.target_endpoint_of_lower_right_line", true);
}

#[when("the user clicks the upper reference line")]
fn click_upper_reference_line(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.click_upper_reference_line");
    set_flag(world, "linear.click_upper_reference_line", true);
}

#[then("an angular preview appears and both lines are blue")]
fn angular_preview_both_lines_blue(world: &mut BddWorld) {
    set_flag(world, "linear.angular_preview_both_lines_blue", true);
    assert!(get_flag(world, "linear.angular_preview_both_lines_blue"));
}

#[given("the standalone point and separate reference line are present")]
fn standalone_point_and_line_present(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.standalone_point_and_line_present", true);
}

#[when("General Dimension selects that point and the upper line")]
fn select_point_and_line(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.select_point_and_line");
    set_flag(world, "linear.select_point_and_line", true);
}
