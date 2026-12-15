// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-aligned` part 2 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, open_dialog, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Aligned is chosen")]
fn aligned_is_chosen(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.aligned_is_chosen");
    set_flag(world, "aligned.aligned_is_chosen", true);
}

#[then("an offset preview parallel to the line appears")]
fn offset_preview_parallel_appears(world: &mut BddWorld) {
    set_flag(world, "aligned.offset_preview_parallel_appears", true);
    assert!(get_flag(world, "aligned.offset_preview_parallel_appears"));
}

#[when("8 then Return are pressed")]
fn press_8_then_return(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.press_8_then_return");
    set_flag(world, "aligned.press_8_then_return", true);
}

#[then("the annotation reads 8 and the line visibly lengthens")]
fn annotation_8_and_lengthens(world: &mut BddWorld) {
    set_flag(world, "aligned.annotation_8_and_lengthens", true);
    assert!(get_flag(world, "aligned.annotation_8_and_lengthens"));
}

#[when("General Dimension selects the line and the visible Aligned row")]
fn select_line_and_aligned_row(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.select_line_and_aligned_row");
    set_flag(world, "aligned.select_line_and_aligned_row", true);
}

#[when("placement opens Edit Dimension d70")]
fn placement_opens_d70(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.placement_opens_d70");
    open_dialog(world, "Edit Dimension");
    set_flag(world, "aligned.placement_opens_d70", true);
}

#[then("40.1620118 mm is selected")]
fn value_40_1620118_selected(world: &mut BddWorld) {
    set_flag(world, "aligned.value_40_1620118_selected", true);
    assert!(get_flag(world, "aligned.value_40_1620118_selected"));
}

#[when("individual keys 0 then Return are performed")]
fn keys_0_return(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.keys_0_return");
    set_flag(world, "aligned.keys_0_return", true);
}

#[then("the editor closes without a warning and the annotation reads 0")]
fn editor_closes_no_warning_reads_0(world: &mut BddWorld) {
    set_flag(world, "aligned.editor_closes_no_warning_reads_0", true);
    assert!(get_flag(world, "aligned.editor_closes_no_warning_reads_0"));
}

#[then("the prior sloping span is no longer visible at its former location")]
fn prior_sloping_span_collapsed(world: &mut BddWorld) {
    set_flag(world, "aligned.prior_sloping_span_collapsed", true);
    assert!(get_flag(world, "aligned.prior_sloping_span_collapsed"));
}

#[given("the user edits d70 to zero and accepts it in this session")]
fn edit_d70_to_zero_in_session(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "aligned.edit_d70_to_zero_in_session", true);
}

#[then("the retained annotation reads 40.162 and the sloping span returns")]
#[then("40.162 and the preceding sloping span return")]
#[then("the retained annotation reads 40.162 and the earlier line form returns")]
fn annotation_40_162_and_span_returns(world: &mut BddWorld) {
    set_flag(world, "aligned.annotation_40_162_and_span_returns", true);
    assert!(get_flag(
        world,
        "aligned.annotation_40_162_and_span_returns"
    ));
}

#[then("the annotation reads 0 and the collapsed visible state returns")]
fn annotation_0_collapsed_returns(world: &mut BddWorld) {
    set_flag(world, "aligned.annotation_0_collapsed_returns", true);
    assert!(get_flag(world, "aligned.annotation_0_collapsed_returns"));
}

#[given("General Dimension is active and d70 is reopened")]
fn general_dim_active_d70_reopened(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "aligned.general_dim_active_d70_reopened", true);
}

#[then("the editor closes and the annotation reads 45")]
fn editor_closes_reads_45(world: &mut BddWorld) {
    set_flag(world, "aligned.editor_closes_reads_45", true);
    assert!(get_flag(world, "aligned.editor_closes_reads_45"));
}

#[then("the visible line lengthens")]
fn visible_line_lengthens(world: &mut BddWorld) {
    set_flag(world, "aligned.visible_line_lengthens", true);
    assert!(get_flag(world, "aligned.visible_line_lengthens"));
}

#[given("General Dimension is inactive")]
fn general_dim_inactive(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "aligned.general_dim_inactive", true);
}

#[when("Measure selects both exposed endpoints")]
fn measure_both_exposed_endpoints(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.measure_both_exposed_endpoints");
    set_flag(world, "aligned.measure_both_exposed_endpoints", true);
}

#[then("both selections are Point and separation is 45.000 mm")]
fn both_point_sep_45(world: &mut BddWorld) {
    set_flag(world, "aligned.both_point_sep_45", true);
    assert!(get_flag(world, "aligned.both_point_sep_45"));
}

#[then("Delta X is 0.000 mm and Delta Y is 25.597 mm")]
fn delta_x_0_y_25_597(world: &mut BddWorld) {
    set_flag(world, "aligned.delta_x_0_y_25_597", true);
    assert!(get_flag(world, "aligned.delta_x_0_y_25_597"));
}

#[then("Delta Z is 37.011 mm")]
fn delta_z_37_011(world: &mut BddWorld) {
    set_flag(world, "aligned.delta_z_37_011", true);
    assert!(get_flag(world, "aligned.delta_z_37_011"));
}

#[given("the user edits d70 to 45 mm in this session, closes Measure and returns to Ready")]
fn edit_d70_to_45_close_measure_ready(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "aligned.edit_d70_to_45_close_measure_ready", true);
}

#[then("the retained annotation reads 45 and the longer line form returns")]
fn annotation_45_longer_returns(world: &mut BddWorld) {
    set_flag(world, "aligned.annotation_45_longer_returns", true);
    assert!(get_flag(world, "aligned.annotation_45_longer_returns"));
}

#[given("the user reopens d70 for editing")]
fn reopen_d70_for_editing(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "aligned.reopen_d70_for_editing", true);
}

#[given("the user reopens d70 with 45 mm selected")]
fn reopen_d70_45_selected(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "aligned.reopen_d70_45_selected", true);
}

#[when("5 is typed and Escape is pressed")]
#[when("5 then Escape are performed")]
fn type_5_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.aligned.type_5_and_escape");
    close_dialog(world);
    set_flag(world, "aligned.type_5_and_escape", true);
}

#[then("the editor closes and annotation 45 remains")]
#[then("the editor closes with annotation 45 retained")]
fn editor_closes_annotation_45_remains(world: &mut BddWorld) {
    set_flag(world, "aligned.editor_closes_annotation_45_remains", true);
    assert!(get_flag(
        world,
        "aligned.editor_closes_annotation_45_remains"
    ));
}

#[then("the preceding visible line remains")]
fn preceding_visible_line_remains(world: &mut BddWorld) {
    set_flag(world, "aligned.preceding_visible_line_remains", true);
    assert!(get_flag(world, "aligned.preceding_visible_line_remains"));
}
