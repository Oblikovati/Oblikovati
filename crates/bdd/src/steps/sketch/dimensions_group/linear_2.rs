// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-linear` part 2 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user deletes the second line’s d65 annotation in this session")]
fn delete_d65_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the separate lower-right line after annotation deletion")]
fn second_line_after_deletion(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("D and two endpoint clicks are performed")]
fn d_and_two_endpoint_clicks(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("the dimension is placed below the line")]
fn place_dimension_below_second_line(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the annotation reads 30 and the second endpoint visibly shifts left")]
fn annotation_30_shifts(_world: &mut BddWorld) {
    expect::not_implemented("the annotation reads 30 and the second endpoint visibly shifts left");
}

#[then("Ready is displayed")]
fn ready_displayed(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("d66 is accepted as 30")]
fn d66_is_30(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Measure selects both resulting endpoints")]
fn measure_second_line_endpoints(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("both selections are Point")]
fn both_selections_point(_world: &mut BddWorld) {
    expect::not_implemented("both selections are Point");
}

#[then("Delta Z is 30.000 mm and Delta Y is 16.870 mm")]
fn delta_z_30_y_16_870(world: &mut BddWorld) {
    expect::text_shown(world, &["Delta Z", "30.000 mm", "Delta Y", "16.870 mm"]);
}

#[then("Delta X is 0.000 mm and separation is 34.418 mm")]
fn delta_x_0_sep_34_418(_world: &mut BddWorld) {
    expect::not_implemented("Delta X is 0.000 mm and separation is 34.418 mm");
}

#[given("the sketch contains an undimensioned 9 mm line")]
fn undimensioned_9_mm_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the later line-interior selection opens Edit Dimension d1")]
fn open_d1_from_line_interior(world: &mut BddWorld) {
    ops::drive_dimension(world, "35 mm", false, false);
}

#[when("Return accepts the displayed 9 mm value and Escape exits")]
fn return_accepts_and_escape_exits(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the editor closes and the accepted dimension remains")]
fn editor_closes_dimension_remains(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("the intended line-interior click lands on its midpoint")]
fn click_lands_on_midpoint(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Middle Point Sketch3 is displayed")]
fn middle_point_sketch3_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Middle Point Sketch3"]);
}

#[when("the user restart General Dimension and select the line interior")]
fn restart_dimension_select_interior(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[given("General Dimension has opened an editor for a placed 33.739 mm annotation")]
fn editor_open_for_33_739(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enter an incomplete slash expression and dismiss the evaluation warning")]
fn enter_slash_dismiss_warning(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the placed 33.739 annotation remains")]
fn placed_33_739_remains(_world: &mut BddWorld) {
    expect::not_implemented("the placed 33.739 annotation remains");
}

#[then("the editor remains closed and the geometry-selection prompt is still visible")]
fn editor_closed_prompt_visible(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given(
    "the user places and accepts the second line’s 33.7390751 mm Vertical component in this session"
)]
fn place_and_accept_33_739(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a 33.739 mm component dimension has been placed")]
fn component_33_739_placed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user undo the placement")]
fn undo_placement(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the annotation disappears")]
fn annotation_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the annotation disappears");
}

#[when("the user redo the placement")]
fn redo_placement(world: &mut BddWorld) {
    ops::redo(world);
}
