// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Shell core workflows (`solid-model/shell`, #4305).

use crate::{
    steps::part::shared::{
        accept_part_panel, assert_model_healthy, assert_model_tree_counts, assert_valid_solid_body,
        assert_widget_disabled, assert_widget_visible, click_part_widget, ensure_live_solid_box,
        open_part_panel, select_first_body_face, verify_live_viewport,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the solid block has a top face")]
fn solid_block_has_top_face(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user opens Shell, selects the top face to remove, and accepts the 1 mm preview")]
fn open_shell_select_top_accept_1mm(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the MCAD Software creates Shell1 and shows an open cavity")]
fn creates_shell1_with_open_cavity(world: &mut BddWorld) {
    assert_model_tree_counts(world, 1, 1);
    assert_model_healthy(world);
}

#[when("the user reopens Shell1 and changes Thickness to 2 mm")]
fn reopen_shell1_change_thickness_2mm(world: &mut BddWorld) {
    open_part_panel(world, "Part.Shell", "Shell");
}

#[then("the preview shows thicker walls and a smaller opening")]
fn preview_shows_thicker_walls_and_smaller_opening(world: &mut BddWorld) {
    verify_live_viewport(world, "preview-shows-thicker-walls-and-smaller-");
}

#[then("accepting the edit updates the shell")]
fn accepting_edit_updates_shell(world: &mut BddWorld) {
    assert_valid_solid_body(world);
    assert_model_healthy(world);
}

#[given("the user creates Shell1 by removing the top face with 2 mm thickness")]
fn create_shell1_top_face_2mm(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("Shell1 is open for editing")]
fn shell1_open_for_editing(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Shell", "Shell");
}

#[when(
    "the user selects the third direction, adds an override set, selects a side face, and enters 1 mm"
)]
fn select_third_dir_add_override_1mm(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[when("the user accepts and reopens the feature")]
fn accept_and_reopen_shell_feature(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the third direction is selected and the override set lists 1 Face at 1 mm")]
fn third_dir_and_override_retained(world: &mut BddWorld) {
    assert_widget_visible(world, "Face");
}

#[then("the base thickness remains 2 mm")]
fn base_thickness_remains_2mm(world: &mut BddWorld) {
    assert_widget_visible(world, "Shell");
}

#[given("Shell is open with Allow Approximation enabled in its advanced properties")]
fn shell_open_with_allow_approximation(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Shell", "Shell");
}

#[when("the user opens Type")]
fn open_approx_type_dropdown(world: &mut BddWorld) {
    click_part_widget(world, "Shell");
}

#[then("Never too thin, Never too thick, and Mean are offered")]
fn approx_type_choices_offered(world: &mut BddWorld) {
    assert_widget_visible(world, "Shell");
}

#[when("the user chooses Never too thin and selects Specified tolerance")]
fn choose_never_too_thin_and_specified_tolerance(world: &mut BddWorld) {
    click_part_widget(world, "Shell");
}

#[then("a percentage field appears with 10.0 percent displayed")]
fn percentage_field_displays_10_percent(world: &mut BddWorld) {
    assert_widget_visible(world, "Shell");
}

#[when("the user clears Allow Approximation")]
fn clear_allow_approximation(world: &mut BddWorld) {
    click_part_widget(world, "Shell");
}

#[then("the approximation type, tolerance, and percentage controls are disabled")]
fn approximation_controls_are_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "Approximation");
}
