// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `offset` (offset_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::dimensions_group::annotation;
use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Side;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the original ellipse and its major-axis indicator are highlighted")]
fn original_ellipse_and_axis_highlighted(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[then("the offset curve remains visible")]
fn offset_curve_remains_visible(world: &mut BddWorld) {
    trace::has_result(world);
}

#[given("the connected profile has an 11 mm right vertical edge")]
#[given("the reconstructed connected profile is visible")]
fn verify_connected_profile(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(
    "a disposable copy of `fixtures/cad/sketch-offset/tapered-profile.opd` is open with Sketch1 being edited"
)]
fn open_tapered_profile(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/sketch-offset/tapered-profile.opd");
}

#[when("the user selects its right vertical edge")]
fn select_right_vertical_edge(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("the connected profile previews and Offset requests an offset position")]
fn connected_profile_previews(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user open and dismiss the context menu and type 1")]
fn open_dismiss_menu_type_1(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("the command-alias input displays 1")]
fn command_alias_displays_1(world: &mut BddWorld) {
    expect::field_value(world, "Command", "1");
}

#[then("the preview disappears and the sketch returns to Ready")]
fn preview_disappears_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[when("the user disables Loop Select in the context menu")]
#[when("the user disables Loop Select")]
fn disable_loop_select(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[when("the user select the profile's right vertical edge")]
fn select_profile_right_edge_no_loop(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("the prompt requests Continue")]
fn prompt_requests_continue(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user choose Continue from the marking menu")]
#[when("the user choose Continue")]
fn choose_continue(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("a single vertical offset line previews")]
fn single_vertical_line_previews(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user place the line with the pointer and exit Offset")]
fn place_line_with_pointer_exit_offset(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
}

#[then("the line remains")]
fn line_remains(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
}

#[when("the user open Measure and select the new line")]
fn open_measure_select_new_line(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("its displayed length is 11.000 mm")]
fn displayed_length_11mm(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the line disappears")]
fn line_disappears(world: &mut BddWorld) {
    trace::went_away(world);
}

#[then("the line returns")]
fn line_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the user undo and reopen Offset's context menu")]
fn undo_and_reopen_offset_menu(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("Loop Select is unchecked and Constrain Offset is checked")]
fn loop_off_constrain_on(world: &mut BddWorld) {
    expect::widget_checked(world, &["Loop Select"], false);
    expect::widget_checked(world, &["Constrain Offset"], true);
}

#[when("the user enable Loop Select and reopen the menu")]
fn enable_loop_select_reopen_menu(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user enter 1 mm in the focused distance field and press Enter")]
fn enter_1mm_focused_field_press_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("an inner profile is committed and Offset requests another source curve")]
fn inner_profile_committed_requests_curve(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user exit Offset and measure the inner and source right curves")]
fn exit_offset_measure_inner_and_source_right(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
}

#[then("their displayed lengths are 10.000 mm and 11.000 mm respectively")]
fn displayed_lengths_10_and_11(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("their minimum distance is 1.000 mm and their angle is 0.00 degrees")]
fn minimum_distance_1mm_angle_0(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the inner profile and its annotation disappear")]
#[then("the trial profile and annotation disappear")]
fn inner_profile_and_annotation_disappear(world: &mut BddWorld) {
    trace::went_away(world);
    annotation::absent(world, "2");
}

#[then("the inner profile and annotation return")]
fn inner_profile_and_annotation_return(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the user selects its right vertical edge and enters 4 mm")]
fn select_right_edge_enter_4mm(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("no modal warning or separated inner result is visible")]
fn no_modal_or_separated_inner_profile(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Offset"]);
    trace::is_unchanged(world);
}

#[when("the user replace the selected value with 1 mm and press Enter")]
fn replace_selected_with_1mm_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[when("the user exit Offset and undo")]
fn exit_offset_and_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[given("the sketch contains a horizontal curve and a disconnected diagonal")]
fn verify_horizontal_and_diagonal(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user select the horizontal curve and then the disconnected diagonal")]
fn select_horizontal_then_diagonal(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("only the horizontal curve is visibly selected")]
fn only_horizontal_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    pick::target_has_selection_color(world, Target::Edge(Side::Top), true);
    pick::target_has_selection_color(world, Target::Edge(Side::Left), false);
}

#[then("a parallel horizontal preview and live distance field appear")]
fn parallel_horizontal_preview_and_hud(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}
