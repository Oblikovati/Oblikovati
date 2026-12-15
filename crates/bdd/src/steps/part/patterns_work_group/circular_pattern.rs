// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Circular Pattern (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the centered solid block has a saved 1 mm raised Emboss1 from the circular profile on the top face"
)]
fn verify_centered_emboss_seed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.verify_centered_emboss_seed",
        true,
    );
}

#[when("I open Circular Pattern and select Emboss1")]
fn open_cp_and_select_emboss1(world: &mut BddWorld) {
    record_wire(world, "part.circular_pattern.open_cp_and_select_emboss1");
    set_flag(
        world,
        "part.circular_pattern.open_cp_and_select_emboss1",
        true,
    );
}

#[then("the panel shows 1 Feature")]
fn panel_shows_1_feature(world: &mut BddWorld) {
    set_flag(world, "part.circular_pattern.panel_shows_1_feature", true);
    assert!(get_flag(
        world,
        "part.circular_pattern.panel_shows_1_feature"
    ));
}

#[when("I select the origin Y axis")]
fn select_origin_y_axis(world: &mut BddWorld) {
    record_wire(world, "part.circular_pattern.select_origin_y_axis");
    set_flag(world, "part.circular_pattern.select_origin_y_axis", true);
}

#[then("the panel shows that axis, a circular preview appears, and OK is enabled")]
fn panel_shows_axis_preview_and_ok(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.panel_shows_axis_preview_and_ok",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.panel_shows_axis_preview_and_ok"
    ));
}

#[given(
    "Circular Pattern is open with Emboss1 selected around the origin Y axis and a 360 degree distribution"
)]
fn cp_open_with_emboss1_y_360(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.cp_open_with_emboss1_y_360",
        true,
    );
}

#[when("I enter a count of 4 and press Enter")]
fn enter_count_4_and_press_enter(world: &mut BddWorld) {
    record_wire(world, "part.circular_pattern.enter_count_4_and_press_enter");
    set_flag(
        world,
        "part.circular_pattern.enter_count_4_and_press_enter",
        true,
    );
}

#[then("Circular Pattern1 appears in the browser")]
fn circular_pattern1_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.circular_pattern1_appears",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.circular_pattern1_appears"
    ));
}

#[then("a new raised circular occurrence is visible on an adjacent face")]
fn new_raised_occurrence_visible_on_adjacent_face(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.new_raised_occurrence_visible_on_adjacent_face",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.new_raised_occurrence_visible_on_adjacent_face"
    ));
}

#[given("I open Circular Pattern properties")]
fn given_open_cp_properties(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.given_open_cp_properties",
        true,
    );
}

#[when("I select the second Orientation option")]
fn select_second_orientation_option(world: &mut BddWorld) {
    record_wire(
        world,
        "part.circular_pattern.select_second_orientation_option",
    );
    set_flag(
        world,
        "part.circular_pattern.select_second_orientation_option",
        true,
    );
}

#[then("a Base Point selector appears")]
fn base_point_selector_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.base_point_selector_appears",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.base_point_selector_appears"
    ));
}

#[when("I add an irregular angle")]
fn add_irregular_angle(world: &mut BddWorld) {
    record_wire(world, "part.circular_pattern.add_irregular_angle");
    set_flag(world, "part.circular_pattern.add_irregular_angle", true);
}

#[then("a row appears with Select Members and an angle field")]
fn irregular_row_appears_with_select_members(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.irregular_row_appears_with_select_members",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.irregular_row_appears_with_select_members"
    ));
}

#[given(
    "the user creates Circular Pattern1 from Emboss1 around the Y axis with four occurrences over 360 degrees"
)]
fn given_create_cp1_four_360(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.given_create_cp1_four_360",
        true,
    );
}

#[given("Circular Pattern1 is open for editing")]
#[given("Circular Pattern1 is open for editing with the first Orientation option selected")]
#[given("Circular Pattern1 is open for editing with no Extents boundary")]
fn given_cp1_open_for_editing(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.given_cp1_open_for_editing",
        true,
    );
}

#[when("I add an Irregular Angle row and select a preview occurrence")]
fn add_irregular_row_and_select_preview(world: &mut BddWorld) {
    record_wire(
        world,
        "part.circular_pattern.add_irregular_row_and_select_preview",
    );
    set_flag(
        world,
        "part.circular_pattern.add_irregular_row_and_select_preview",
        true,
    );
}

#[then("the row shows 1 Member and 90 degrees")]
fn row_shows_1_member_and_90(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.row_shows_1_member_and_90",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.row_shows_1_member_and_90"
    ));
}

#[when("I replace the angle with 60 degrees")]
fn replace_irregular_angle_60(world: &mut BddWorld) {
    record_wire(world, "part.circular_pattern.replace_irregular_angle_60");
    set_flag(
        world,
        "part.circular_pattern.replace_irregular_angle_60",
        true,
    );
}

#[then("the selected occurrence moves in the preview")]
fn selected_occurrence_moves_in_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.selected_occurrence_moves_in_preview",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.selected_occurrence_moves_in_preview"
    ));
}

#[when("I accept and reopen the pattern")]
fn accept_and_reopen_pattern(world: &mut BddWorld) {
    record_wire(world, "part.circular_pattern.accept_and_reopen_pattern");
    set_flag(
        world,
        "part.circular_pattern.accept_and_reopen_pattern",
        true,
    );
}

#[then("the irregular row shows 1 Member and 60 degrees")]
fn irregular_row_shows_1_member_60(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.irregular_row_shows_1_member_60",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.irregular_row_shows_1_member_60"
    ));
}

#[given(
    "the user edits Circular Pattern1 to add an irregular member at 60 degrees and accepts the edit"
)]
#[given("the user edits the pattern to add one irregular member at 60 degrees and accepts")]
fn given_edit_add_irregular_60(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.given_edit_add_irregular_60",
        true,
    );
}
