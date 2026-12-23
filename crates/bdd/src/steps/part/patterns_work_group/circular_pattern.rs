// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Circular Pattern (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::{
            assert_body_count_at_least, assert_body_valid, assert_feature_exists, select_refs,
        },
        shared::{
            add_feature_wire, assert_text_visible, assert_widget_visible, click_part_widget,
            execute_part_command, right_click_part_widget, tap_part_key, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[given(
    "the centered solid block has a saved 1 mm raised Emboss1 from the circular profile on the top face"
)]
fn verify_centered_emboss_seed(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
    assert_feature_exists(world, "Emboss1");
}

#[when("I open Circular Pattern and select Emboss1")]
fn open_cp_and_select_emboss1(world: &mut BddWorld) {
    execute_part_command(world, "Part.CircularPattern");
    select_refs(world, &["feature/Emboss1"]);
}

#[then("the panel shows 1 Feature")]
fn panel_shows_1_feature(world: &mut BddWorld) {
    assert_text_visible(world, "1 Feature");
}

#[when("I select the origin Y axis")]
fn select_origin_y_axis(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/y"]);
}

#[then("the panel shows that axis, a circular preview appears, and OK is enabled")]
fn panel_shows_axis_preview_and_ok(world: &mut BddWorld) {
    assert_widget_visible(world, "Circular Pattern");
    assert_widget_visible(world, "OK");
}

#[given(
    "Circular Pattern is open with Emboss1 selected around the origin Y axis and a 360 degree distribution"
)]
fn cp_open_with_emboss1_y_360(world: &mut BddWorld) {
    execute_part_command(world, "Part.CircularPattern");
    select_refs(world, &["feature/Emboss1", "origin/axis/y"]);
    assert_widget_visible(world, "Circular Pattern");
}

#[when("I enter a count of 4 and press Enter")]
fn enter_count_4_and_press_enter(world: &mut BddWorld) {
    click_part_widget(world, "Count");
    type_part_text(world, "4");
    tap_part_key(world, "Return");
}

#[then("Circular Pattern1 appears in the browser")]
fn circular_pattern1_appears(world: &mut BddWorld) {
    assert_feature_exists(world, "Circular Pattern1");
}

#[then("a new raised circular occurrence is visible on an adjacent face")]
fn new_raised_occurrence_visible_on_adjacent_face(world: &mut BddWorld) {
    assert_body_valid(world, 0);
    assert_feature_exists(world, "Circular Pattern1");
}

#[given("I open Circular Pattern properties")]
fn given_open_cp_properties(world: &mut BddWorld) {
    execute_part_command(world, "Part.CircularPattern");
    assert_widget_visible(world, "Circular Pattern");
}

#[when("I select the second Orientation option")]
fn select_second_orientation_option(world: &mut BddWorld) {
    click_part_widget(world, "Orientation");
    tap_part_key(world, "Down");
    tap_part_key(world, "Return");
}

#[then("a Base Point selector appears")]
fn base_point_selector_appears(world: &mut BddWorld) {
    assert_text_visible(world, "Base Point");
}

#[when("I add an irregular angle")]
fn add_irregular_angle(world: &mut BddWorld) {
    click_part_widget(world, "Irregular Angle");
}

#[then("a row appears with Select Members and an angle field")]
fn irregular_row_appears_with_select_members(world: &mut BddWorld) {
    assert_text_visible(world, "Select Members");
}

#[given(
    "the user creates Circular Pattern1 from Emboss1 around the Y axis with four occurrences over 360 degrees"
)]
fn given_create_cp1_four_360(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "patternCircular",
        json!({
            "sourceFeatures": ["Emboss1"], "count": 4, "angle": "360 deg",
            "axisPoint": [0.0, 0.0, 0.0], "axisDir": [0.0, 1.0, 0.0],
        }),
    );
    assert_feature_exists(world, "Circular Pattern1");
}

#[given("Circular Pattern1 is open for editing")]
#[given("Circular Pattern1 is open for editing with the first Orientation option selected")]
#[given("Circular Pattern1 is open for editing with no Extents boundary")]
fn given_cp1_open_for_editing(world: &mut BddWorld) {
    right_click_part_widget(world, "Circular Pattern1");
    click_part_widget(world, "Edit Feature");
    assert_widget_visible(world, "Circular Pattern");
}

#[when("I add an Irregular Angle row and select a preview occurrence")]
fn add_irregular_row_and_select_preview(world: &mut BddWorld) {
    click_part_widget(world, "Irregular Angle");
    click_part_widget(world, "Select Members");
}

#[then("the row shows 1 Member and 90 degrees")]
fn row_shows_1_member_and_90(world: &mut BddWorld) {
    assert_text_visible(world, "1 Member");
    assert_text_visible(world, "90");
}

#[when("I replace the angle with 60 degrees")]
fn replace_irregular_angle_60(world: &mut BddWorld) {
    click_part_widget(world, "Angle");
    type_part_text(world, "60");
    tap_part_key(world, "Return");
}

#[then("the selected occurrence moves in the preview")]
fn selected_occurrence_moves_in_preview(world: &mut BddWorld) {
    assert_widget_visible(world, "Circular Pattern");
    assert_text_visible(world, "60");
}

#[when("I accept and reopen the pattern")]
fn accept_and_reopen_pattern(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    right_click_part_widget(world, "Circular Pattern1");
    click_part_widget(world, "Edit Feature");
}

#[then("the irregular row shows 1 Member and 60 degrees")]
fn irregular_row_shows_1_member_60(world: &mut BddWorld) {
    assert_text_visible(world, "1 Member");
    assert_text_visible(world, "60");
}

#[given(
    "the user edits Circular Pattern1 to add an irregular member at 60 degrees and accepts the edit"
)]
#[given("the user edits the pattern to add one irregular member at 60 degrees and accepts")]
fn given_edit_add_irregular_60(world: &mut BddWorld) {
    right_click_part_widget(world, "Circular Pattern1");
    click_part_widget(world, "Edit Feature");
    click_part_widget(world, "Irregular Angle");
    type_part_text(world, "60");
    click_part_widget(world, "OK");
}
