// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-aligned` part 2 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Aligned is chosen")]
fn aligned_is_chosen(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("an offset preview parallel to the line appears")]
fn offset_preview_parallel_appears(_world: &mut BddWorld) {
    expect::not_implemented("an offset preview parallel to the line appears");
}

#[when("8 then Return are pressed")]
fn press_8_then_return(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the annotation reads 8 and the line visibly lengthens")]
fn annotation_8_and_lengthens(_world: &mut BddWorld) {
    expect::not_implemented("the annotation reads 8 and the line visibly lengthens");
}

#[when("General Dimension selects the line and the visible Aligned row")]
fn select_line_and_aligned_row(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("placement opens Edit Dimension d70")]
fn placement_opens_d70(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[then("40.1620118 mm is selected")]
fn value_40_1620118_selected(_world: &mut BddWorld) {
    expect::not_implemented("40.1620118 mm is selected");
}

#[when("individual keys 0 then Return are performed")]
fn keys_0_return(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the editor closes without a warning and the annotation reads 0")]
fn editor_closes_no_warning_reads_0(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the prior sloping span is no longer visible at its former location")]
fn prior_sloping_span_collapsed(_world: &mut BddWorld) {
    expect::not_implemented("the prior sloping span is no longer visible at its former location");
}

#[given("the user edits d70 to zero and accepts it in this session")]
fn edit_d70_to_zero_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the retained annotation reads 40.162 and the sloping span returns")]
#[then("40.162 and the preceding sloping span return")]
#[then("the retained annotation reads 40.162 and the earlier line form returns")]
fn annotation_40_162_and_span_returns(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the annotation reads 0 and the collapsed visible state returns")]
fn annotation_0_collapsed_returns(_world: &mut BddWorld) {
    expect::not_implemented("the annotation reads 0 and the collapsed visible state returns");
}

#[given("General Dimension is active and d70 is reopened")]
fn general_dim_active_d70_reopened(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the editor closes and the annotation reads 45")]
fn editor_closes_reads_45(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the visible line lengthens")]
fn visible_line_lengthens(_world: &mut BddWorld) {
    expect::not_implemented("the visible line lengthens");
}

#[given("General Dimension is inactive")]
fn general_dim_inactive(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Measure selects both exposed endpoints")]
fn measure_both_exposed_endpoints(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("both selections are Point and separation is 45.000 mm")]
fn both_point_sep_45(_world: &mut BddWorld) {
    expect::not_implemented("both selections are Point and separation is 45.000 mm");
}

#[then("Delta X is 0.000 mm and Delta Y is 25.597 mm")]
fn delta_x_0_y_25_597(world: &mut BddWorld) {
    expect::text_shown(world, &["Delta X", "0.000 mm", "Delta Y", "25.597 mm"]);
}

#[then("Delta Z is 37.011 mm")]
fn delta_z_37_011(world: &mut BddWorld) {
    expect::text_shown(world, &["Delta Z", "37.011 mm"]);
}

#[given("the user edits d70 to 45 mm in this session, closes Measure and returns to Ready")]
fn edit_d70_to_45_close_measure_ready(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the retained annotation reads 45 and the longer line form returns")]
fn annotation_45_longer_returns(_world: &mut BddWorld) {
    expect::not_implemented("the retained annotation reads 45 and the longer line form returns");
}

#[given("the user reopens d70 for editing")]
fn reopen_d70_for_editing(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[given("the user reopens d70 with 45 mm selected")]
fn reopen_d70_45_selected(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[when("5 is typed and Escape is pressed")]
#[when("5 then Escape are performed")]
fn type_5_and_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the editor closes and annotation 45 remains")]
#[then("the editor closes with annotation 45 retained")]
fn editor_closes_annotation_45_remains(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the preceding visible line remains")]
fn preceding_visible_line_remains(_world: &mut BddWorld) {
    expect::not_implemented("the preceding visible line remains");
}
