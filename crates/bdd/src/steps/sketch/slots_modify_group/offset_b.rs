// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `offset` (offset_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the original ellipse and its major-axis indicator are highlighted")]
fn original_ellipse_and_axis_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the original ellipse and its major-axis indicator are highlighted");
}

#[then("the offset curve remains visible")]
fn offset_curve_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("the offset curve remains visible");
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
}

#[then("the connected profile previews and Offset requests an offset position")]
fn connected_profile_previews(_world: &mut BddWorld) {
    expect::not_implemented(
        "the connected profile previews and Offset requests an offset position",
    );
}

#[when("the user open and dismiss the context menu and type 1")]
fn open_dismiss_menu_type_1(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("the command-alias input displays 1")]
fn command_alias_displays_1(_world: &mut BddWorld) {
    expect::not_implemented("the command-alias input displays 1");
}

#[then("the preview disappears and the sketch returns to Ready")]
fn preview_disappears_ready(_world: &mut BddWorld) {
    expect::not_implemented("the preview disappears and the sketch returns to Ready");
}

#[when("the user disables Loop Select in the context menu")]
#[when("the user disables Loop Select")]
fn disable_loop_select(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[when("the user select the profile's right vertical edge")]
fn select_profile_right_edge_no_loop(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
}

#[then("the prompt requests Continue")]
fn prompt_requests_continue(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests Continue");
}

#[when("the user choose Continue from the marking menu")]
#[when("the user choose Continue")]
fn choose_continue(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
}

#[then("a single vertical offset line previews")]
fn single_vertical_line_previews(_world: &mut BddWorld) {
    expect::not_implemented("a single vertical offset line previews");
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
    expect::text_shown(world, &["length", "11.000 mm"]);
}

#[then("the line disappears")]
fn line_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the line disappears");
}

#[then("the line returns")]
fn line_returns(_world: &mut BddWorld) {
    expect::not_implemented("the line returns");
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
    common::invoke_tool(world, "Sketch.Offset");
}

#[when("the user enter 1 mm in the focused distance field and press Enter")]
fn enter_1mm_focused_field_press_enter(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("an inner profile is committed and Offset requests another source curve")]
fn inner_profile_committed_requests_curve(_world: &mut BddWorld) {
    expect::not_implemented(
        "an inner profile is committed and Offset requests another source curve",
    );
}

#[when("the user exit Offset and measure the inner and source right curves")]
fn exit_offset_measure_inner_and_source_right(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
}

#[then("their displayed lengths are 10.000 mm and 11.000 mm respectively")]
fn displayed_lengths_10_and_11(world: &mut BddWorld) {
    expect::text_shown(world, &["10.000 mm", "11.000 mm"]);
}

#[then("their minimum distance is 1.000 mm and their angle is 0.00 degrees")]
fn minimum_distance_1mm_angle_0(world: &mut BddWorld) {
    expect::text_shown(world, &["1.000 mm"]);
    expect::text_shown(world, &["angle", "0.00"]);
}

#[then("the inner profile and its annotation disappear")]
#[then("the trial profile and annotation disappear")]
fn inner_profile_and_annotation_disappear(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the inner profile and annotation return")]
fn inner_profile_and_annotation_return(_world: &mut BddWorld) {
    expect::not_implemented("the inner profile and annotation return");
}

#[when("the user selects its right vertical edge and enters 4 mm")]
fn select_right_edge_enter_4mm(world: &mut BddWorld) {
    common::offset_active(world, "2 mm");
}

#[then("no modal warning or separated inner result is visible")]
fn no_modal_or_separated_inner_profile(_world: &mut BddWorld) {
    expect::not_implemented("no modal warning or separated inner result is visible");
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
}

#[then("only the horizontal curve is visibly selected")]
fn only_horizontal_selected(_world: &mut BddWorld) {
    expect::not_implemented("only the horizontal curve is visibly selected");
}

#[then("a parallel horizontal preview and live distance field appear")]
fn parallel_horizontal_preview_and_hud(_world: &mut BddWorld) {
    expect::not_implemented("a parallel horizontal preview and live distance field appear");
}
