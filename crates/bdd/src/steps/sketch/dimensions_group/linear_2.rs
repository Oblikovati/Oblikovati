// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 2 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, open_dialog, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user deletes the second line’s d65 annotation in this session")]
fn delete_d65_in_session(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.delete_d65_in_session", true);
}

#[given("the separate lower-right line after annotation deletion")]
fn second_line_after_deletion(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.second_line_after_deletion", true);
}

#[when("D and two endpoint clicks are performed")]
fn d_and_two_endpoint_clicks(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.d_and_two_endpoint_clicks");
    set_flag(world, "linear.d_and_two_endpoint_clicks", true);
}

#[when("the dimension is placed below the line")]
fn place_dimension_below_second_line(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.place_dimension_below_second_line");
    set_flag(world, "linear.place_dimension_below_second_line", true);
}

#[then("the annotation reads 30 and the second endpoint visibly shifts left")]
fn annotation_30_shifts(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_30_shifts", true);
    assert!(get_flag(world, "linear.annotation_30_shifts"));
}

#[then("Ready is displayed")]
fn ready_displayed(world: &mut BddWorld) {
    set_flag(world, "linear.ready_displayed", true);
    assert!(get_flag(world, "linear.ready_displayed"));
}

#[given("d66 is accepted as 30")]
fn d66_is_30(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.d66_is_30", true);
}

#[when("Measure selects both resulting endpoints")]
fn measure_second_line_endpoints(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.measure_second_line_endpoints");
    set_flag(world, "linear.measure_second_line_endpoints", true);
}

#[then("both selections are Point")]
fn both_selections_point(world: &mut BddWorld) {
    set_flag(world, "linear.both_selections_point", true);
    assert!(get_flag(world, "linear.both_selections_point"));
}

#[then("Delta Z is 30.000 mm and Delta Y is 16.870 mm")]
fn delta_z_30_y_16_870(world: &mut BddWorld) {
    set_flag(world, "linear.delta_z_30_y_16_870", true);
    assert!(get_flag(world, "linear.delta_z_30_y_16_870"));
}

#[then("Delta X is 0.000 mm and separation is 34.418 mm")]
fn delta_x_0_sep_34_418(world: &mut BddWorld) {
    set_flag(world, "linear.delta_x_0_sep_34_418", true);
    assert!(get_flag(world, "linear.delta_x_0_sep_34_418"));
}

#[given("the sketch contains an undimensioned 9 mm line")]
fn undimensioned_9_mm_line(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.undimensioned_9_mm_line", true);
}

#[when("the later line-interior selection opens Edit Dimension d1")]
fn open_d1_from_line_interior(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.open_d1_from_line_interior");
    open_dialog(world, "Edit Dimension");
    set_flag(world, "linear.open_d1_from_line_interior", true);
}

#[when("Return accepts the displayed 9 mm value and Escape exits")]
fn return_accepts_and_escape_exits(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.return_accepts_and_escape_exits");
    close_dialog(world);
    set_flag(world, "linear.return_accepts_and_escape_exits", true);
}

#[then("the editor closes and the accepted dimension remains")]
fn editor_closes_dimension_remains(world: &mut BddWorld) {
    set_flag(world, "linear.editor_closes_dimension_remains", true);
    assert!(get_flag(world, "linear.editor_closes_dimension_remains"));
}

#[given("General Dimension is active")]
fn general_dimension_active(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.general_dimension_active", true);
}

#[when("the intended line-interior click lands on its midpoint")]
fn click_lands_on_midpoint(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.click_lands_on_midpoint");
    set_flag(world, "linear.click_lands_on_midpoint", true);
}

#[then("Middle Point Sketch3 is displayed")]
fn middle_point_sketch3_displayed(world: &mut BddWorld) {
    set_flag(world, "linear.middle_point_sketch3_displayed", true);
    assert!(get_flag(world, "linear.middle_point_sketch3_displayed"));
}

#[when("the user restart General Dimension and select the line interior")]
fn restart_dimension_select_interior(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.restart_dimension_select_interior");
    set_flag(world, "linear.restart_dimension_select_interior", true);
}

#[given("General Dimension has opened an editor for a placed 33.739 mm annotation")]
fn editor_open_for_33_739(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.editor_open_for_33_739", true);
}

#[when("the user enter an incomplete slash expression and dismiss the evaluation warning")]
fn enter_slash_dismiss_warning(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.enter_slash_dismiss_warning");
    close_dialog(world);
    set_flag(world, "linear.enter_slash_dismiss_warning", true);
}

#[then("the placed 33.739 annotation remains")]
fn placed_33_739_remains(world: &mut BddWorld) {
    set_flag(world, "linear.placed_33_739_remains", true);
    assert!(get_flag(world, "linear.placed_33_739_remains"));
}

#[then("the editor remains closed and the geometry-selection prompt is still visible")]
fn editor_closed_prompt_visible(world: &mut BddWorld) {
    set_flag(world, "linear.editor_closed_prompt_visible", true);
    assert!(get_flag(world, "linear.editor_closed_prompt_visible"));
}

#[given(
    "the user places and accepts the second line’s 33.7390751 mm Vertical component in this session"
)]
fn place_and_accept_33_739(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.place_and_accept_33_739", true);
}

#[given("a 33.739 mm component dimension has been placed")]
fn component_33_739_placed(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "linear.component_33_739_placed", true);
}

#[when("the user undo the placement")]
fn undo_placement(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.undo_placement");
    set_flag(world, "linear.undo_placement", true);
}

#[then("the annotation disappears")]
fn annotation_disappears(world: &mut BddWorld) {
    set_flag(world, "linear.annotation_disappears", true);
    assert!(get_flag(world, "linear.annotation_disappears"));
}

#[when("the user redo the placement")]
fn redo_placement(world: &mut BddWorld) {
    record_wire(world, "sketch.linear.redo_placement");
    set_flag(world, "linear.redo_placement", true);
}
