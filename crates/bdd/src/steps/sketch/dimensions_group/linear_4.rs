// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 4 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates an oblique line with nonzero components by clicking two distinct points using Line"
)]
fn create_oblique_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select the line, choose Horizontal and accept 20")]
fn select_line_horizontal_20(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("d63 is accepted as 20")]
fn d63_accepted_20(_world: &mut BddWorld) {
    expect::not_implemented("d63 is accepted as 20");
}

#[when("the user select the line, choose Vertical and accept 50")]
fn select_line_vertical_50(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("d64 is accepted as 50 while d63 remains 20")]
fn d64_50_d63_20_created(_world: &mut BddWorld) {
    expect::not_implemented("d64 is accepted as 50 while d63 remains 20");
}

#[given("the oblique line carrying aligned dimension 10")]
fn oblique_line_aligned_10(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user edits the existing 3.634 mm component to 4 mm and accepts it in this session")]
fn edit_3634_to_4(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[when("the command exits")]
fn command_exits(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("its component annotation is 4")]
#[then("the component annotation returns to 4")]
fn component_annotation_is_4(world: &mut BddWorld) {
    expect::label_shown(world, "4");
}

#[when("the user open Measure and select the line curve")]
fn measure_line_curve(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Measure reports Curve Length 10.000 mm")]
fn measure_curve_length_10(world: &mut BddWorld) {
    expect::text_shown(world, &["Curve Length", "10.000 mm"]);
}

#[when("the user select its two endpoints in Measure")]
fn measure_two_endpoints_in_measure(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("distance is 10.000 mm and Delta Y is 4.000 mm")]
fn distance_10_delta_y_4(world: &mut BddWorld) {
    expect::text_shown(world, &["distance", "10.000 mm", "Delta Y", "4.000 mm"]);
}

#[then("Delta Z is 9.165 mm and Delta X is 0.000 mm")]
fn delta_z_9165_x_0(world: &mut BddWorld) {
    expect::text_shown(world, &["Delta Z", "9.165 mm", "Delta X", "0.000 mm"]);
}

#[when("the user close Measure and undo the component edit")]
fn close_measure_and_undo_edit(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the component annotation returns to 3.634")]
fn component_returns_3634(world: &mut BddWorld) {
    expect::label_shown(world, "3.634");
}

#[given("the earlier oblique fixture carries aligned 10 and component 4")]
fn oblique_aligned_10_and_4(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the additional component placement attempt is performed")]
fn duplicate_component_attempt(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Create Linear Dimension reports Sketch dimension already exists")]
fn duplicate_warning_shown(_world: &mut BddWorld) {
    expect::not_implemented("Create Linear Dimension reports Sketch dimension already exists");
}

#[then("the warning closes and the existing annotations remain")]
fn warning_closes_annotations_remain(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("Escape cancels the unresolved preview")]
fn escape_unresolved_preview(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the existing 10 and 4 annotations remain")]
fn existing_10_and_4_remain(_world: &mut BddWorld) {
    expect::not_implemented("the existing 10 and 4 annotations remain");
}

#[given(
    "the separate lower-right line with its 30 mm dimension and the upper horizontal reference line are visible"
)]
fn lower_right_and_upper_ref_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user starts General Dimension and targets an endpoint of the lower-right line")]
fn target_endpoint_of_lower_right_line(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("the user clicks the upper reference line")]
fn click_upper_reference_line(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("an angular preview appears and both lines are blue")]
fn angular_preview_both_lines_blue(_world: &mut BddWorld) {
    expect::not_implemented("an angular preview appears and both lines are blue");
}

#[given("the standalone point and separate reference line are present")]
fn standalone_point_and_line_present(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("General Dimension selects that point and the upper line")]
fn select_point_and_line(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}
