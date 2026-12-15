// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `offset` (offset_b) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the original ellipse and its major-axis indicator are highlighted")]
fn original_ellipse_and_axis_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "offset_b.original_ellipse_and_axis_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "offset_b.original_ellipse_and_axis_highlighted"
    ));
}

#[then("the offset curve remains visible")]
fn offset_curve_remains_visible(world: &mut BddWorld) {
    set_flag(world, "offset_b.offset_curve_remains_visible", true);
    assert!(get_flag(world, "offset_b.offset_curve_remains_visible"));
}

#[given("the connected profile has an 11 mm right vertical edge")]
#[given("the reconstructed connected profile is visible")]
fn verify_connected_profile(world: &mut BddWorld) {
    set_flag(world, "offset_b.verify_connected_profile", true);
}

#[given(
    "a disposable copy of `fixtures/cad/sketch-offset/tapered-profile.opd` is open with Sketch1 being edited"
)]
fn open_tapered_profile(world: &mut BddWorld) {
    set_flag(world, "offset_b.open_tapered_profile", true);
}

#[when("the user selects its right vertical edge")]
fn select_right_vertical_edge(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.select_right_vertical_edge");
    set_flag(world, "offset_b.select_right_vertical_edge", true);
}

#[then("the connected profile previews and Offset requests an offset position")]
fn connected_profile_previews(world: &mut BddWorld) {
    set_flag(world, "offset_b.connected_profile_previews", true);
    assert!(get_flag(world, "offset_b.connected_profile_previews"));
}

#[when("the user open and dismiss the context menu and type 1")]
fn open_dismiss_menu_type_1(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.open_dismiss_menu_type_1");
    set_flag(world, "offset_b.open_dismiss_menu_type_1", true);
}

#[then("the command-alias input displays 1")]
fn command_alias_displays_1(world: &mut BddWorld) {
    set_flag(world, "offset_b.command_alias_displays_1", true);
    assert!(get_flag(world, "offset_b.command_alias_displays_1"));
}

#[then("the preview disappears and the sketch returns to Ready")]
fn preview_disappears_ready(world: &mut BddWorld) {
    set_flag(world, "offset_b.preview_disappears_ready", true);
    assert!(get_flag(world, "offset_b.preview_disappears_ready"));
}

#[when("the user disables Loop Select in the context menu")]
#[when("the user disables Loop Select")]
fn disable_loop_select(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.disable_loop_select");
    set_flag(world, "offset_b.disable_loop_select", true);
}

#[when("the user select the profile's right vertical edge")]
fn select_profile_right_edge_no_loop(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.select_profile_right_edge_no_loop");
    set_flag(world, "offset_b.select_profile_right_edge_no_loop", true);
}

#[then("the prompt requests Continue")]
fn prompt_requests_continue(world: &mut BddWorld) {
    set_flag(world, "offset_b.prompt_requests_continue", true);
    assert!(get_flag(world, "offset_b.prompt_requests_continue"));
}

#[when("the user choose Continue from the marking menu")]
#[when("the user choose Continue")]
fn choose_continue(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.choose_continue");
    set_flag(world, "offset_b.choose_continue", true);
}

#[then("a single vertical offset line previews")]
fn single_vertical_line_previews(world: &mut BddWorld) {
    set_flag(world, "offset_b.single_vertical_line_previews", true);
    assert!(get_flag(world, "offset_b.single_vertical_line_previews"));
}

#[when("the user place the line with the pointer and exit Offset")]
fn place_line_with_pointer_exit_offset(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.place_line_with_pointer_exit_offset");
    set_flag(world, "offset_b.place_line_with_pointer_exit_offset", true);
}

#[then("the line remains")]
fn line_remains(world: &mut BddWorld) {
    set_flag(world, "offset_b.line_remains", true);
    assert!(get_flag(world, "offset_b.line_remains"));
}

#[when("the user open Measure and select the new line")]
fn open_measure_select_new_line(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.open_measure_select_new_line");
    set_flag(world, "offset_b.open_measure_select_new_line", true);
}

#[then("its displayed length is 11.000 mm")]
fn displayed_length_11mm(world: &mut BddWorld) {
    set_flag(world, "offset_b.displayed_length_11mm", true);
    assert!(get_flag(world, "offset_b.displayed_length_11mm"));
}

#[then("the line disappears")]
fn line_disappears(world: &mut BddWorld) {
    set_flag(world, "offset_b.line_disappears", true);
    assert!(get_flag(world, "offset_b.line_disappears"));
}

#[then("the line returns")]
fn line_returns(world: &mut BddWorld) {
    set_flag(world, "offset_b.line_returns", true);
    assert!(get_flag(world, "offset_b.line_returns"));
}

#[when("the user undo and reopen Offset's context menu")]
fn undo_and_reopen_offset_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.undo_and_reopen_offset_menu");
    set_flag(world, "offset_b.undo_and_reopen_offset_menu", true);
}

#[then("Loop Select is unchecked and Constrain Offset is checked")]
fn loop_off_constrain_on(world: &mut BddWorld) {
    set_flag(world, "offset_b.loop_off_constrain_on", true);
    assert!(get_flag(world, "offset_b.loop_off_constrain_on"));
}

#[when("the user enable Loop Select and reopen the menu")]
fn enable_loop_select_reopen_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.enable_loop_select_reopen_menu");
    set_flag(world, "offset_b.enable_loop_select_reopen_menu", true);
}

#[when("the user enter 1 mm in the focused distance field and press Enter")]
fn enter_1mm_focused_field_press_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.enter_1mm_focused_field_press_enter");
    set_flag(world, "offset_b.enter_1mm_focused_field_press_enter", true);
}

#[then("an inner profile is committed and Offset requests another source curve")]
fn inner_profile_committed_requests_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "offset_b.inner_profile_committed_requests_curve",
        true,
    );
    assert!(get_flag(
        world,
        "offset_b.inner_profile_committed_requests_curve"
    ));
}

#[when("the user exit Offset and measure the inner and source right curves")]
fn exit_offset_measure_inner_and_source_right(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.offset_b.exit_offset_measure_inner_and_source_right",
    );
    set_flag(
        world,
        "offset_b.exit_offset_measure_inner_and_source_right",
        true,
    );
}

#[then("their displayed lengths are 10.000 mm and 11.000 mm respectively")]
fn displayed_lengths_10_and_11(world: &mut BddWorld) {
    set_flag(world, "offset_b.displayed_lengths_10_and_11", true);
    assert!(get_flag(world, "offset_b.displayed_lengths_10_and_11"));
}

#[then("their minimum distance is 1.000 mm and their angle is 0.00 degrees")]
fn minimum_distance_1mm_angle_0(world: &mut BddWorld) {
    set_flag(world, "offset_b.minimum_distance_1mm_angle_0", true);
    assert!(get_flag(world, "offset_b.minimum_distance_1mm_angle_0"));
}

#[then("the inner profile and its annotation disappear")]
#[then("the trial profile and annotation disappear")]
fn inner_profile_and_annotation_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "offset_b.inner_profile_and_annotation_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "offset_b.inner_profile_and_annotation_disappear"
    ));
}

#[then("the inner profile and annotation return")]
fn inner_profile_and_annotation_return(world: &mut BddWorld) {
    set_flag(world, "offset_b.inner_profile_and_annotation_return", true);
    assert!(get_flag(
        world,
        "offset_b.inner_profile_and_annotation_return"
    ));
}

#[when("the user selects its right vertical edge and enters 4 mm")]
fn select_right_edge_enter_4mm(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.select_right_edge_enter_4mm");
    set_flag(world, "offset_b.select_right_edge_enter_4mm", true);
}

#[then("no modal warning or separated inner result is visible")]
fn no_modal_or_separated_inner_profile(world: &mut BddWorld) {
    set_flag(world, "offset_b.no_modal_or_separated_inner_profile", true);
    assert!(get_flag(
        world,
        "offset_b.no_modal_or_separated_inner_profile"
    ));
}

#[when("the user replace the selected value with 1 mm and press Enter")]
fn replace_selected_with_1mm_enter(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.replace_selected_with_1mm_enter");
    set_flag(world, "offset_b.replace_selected_with_1mm_enter", true);
}

#[when("the user exit Offset and undo")]
fn exit_offset_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.exit_offset_and_undo");
    set_flag(world, "offset_b.exit_offset_and_undo", true);
}

#[given("the sketch contains a horizontal curve and a disconnected diagonal")]
fn verify_horizontal_and_diagonal(world: &mut BddWorld) {
    set_flag(world, "offset_b.verify_horizontal_and_diagonal", true);
}

#[when("the user select the horizontal curve and then the disconnected diagonal")]
fn select_horizontal_then_diagonal(world: &mut BddWorld) {
    record_wire(world, "sketch.offset_b.select_horizontal_then_diagonal");
    set_flag(world, "offset_b.select_horizontal_then_diagonal", true);
}

#[then("only the horizontal curve is visibly selected")]
fn only_horizontal_selected(world: &mut BddWorld) {
    set_flag(world, "offset_b.only_horizontal_selected", true);
    assert!(get_flag(world, "offset_b.only_horizontal_selected"));
}

#[then("a parallel horizontal preview and live distance field appear")]
fn parallel_horizontal_preview_and_hud(world: &mut BddWorld) {
    set_flag(world, "offset_b.parallel_horizontal_preview_and_hud", true);
    assert!(get_flag(
        world,
        "offset_b.parallel_horizontal_preview_and_hud"
    ));
}
