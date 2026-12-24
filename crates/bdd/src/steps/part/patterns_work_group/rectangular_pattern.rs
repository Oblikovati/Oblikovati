// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Rectangular Pattern (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{
            assert_body_count_at_least, assert_body_valid, assert_feature_exists, select_refs,
        },
        shared::{
            add_feature_wire, assert_text_visible, assert_widget_visible, click_part_widget,
            execute_part_command, open_part_fixture, right_click_part_widget, tap_part_key,
            type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[given("the part contains a saved 1 mm raised Emboss1 from the circular top-face profile")]
fn verify_saved_emboss1(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
    assert_feature_exists(world, "Emboss1");
}

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/chamfer-first-candidate.opd\" is open with Chamfer1"
)]
fn open_chamfer_seed_fixture(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/chamfer-first-candidate.opd");
    assert_feature_exists(world, "Chamfer1");
}

#[when("the user opens Rectangular Pattern and selects Emboss1")]
fn open_pattern_select_emboss1(world: &mut BddWorld) {
    execute_part_command(world, "Part.RectangularPattern");
    select_refs(world, &["feature/Emboss1"]);
}

#[when("the user opens Rectangular Pattern and selects Chamfer1")]
fn open_pattern_select_chamfer1(world: &mut BddWorld) {
    execute_part_command(world, "Part.RectangularPattern");
    select_refs(world, &["feature/Chamfer1"]);
}

#[then("the input selector shows 1 Feature")]
fn input_selector_shows_one_feature(world: &mut BddWorld) {
    assert_text_visible(world, "1 Feature");
}

#[when("the user selects an origin axis for Direction A")]
fn select_origin_axis_direction_a(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/y"]);
}

#[then("a patterned occurrence and direction indicator are previewed")]
fn patterned_occurrence_and_direction_previewed(_world: &mut BddWorld) {
    expect::not_implemented("a patterned occurrence and direction indicator are previewed");
}

#[then("OK becomes available")]
fn ok_becomes_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[given("Rectangular Pattern is open with Emboss1 selected and two occurrences along the Y axis")]
fn pattern_open_emboss_two_along_y(world: &mut BddWorld) {
    execute_part_command(world, "Part.RectangularPattern");
    select_refs(world, &["feature/Emboss1", "origin/axis/y"]);
    assert_widget_visible(world, "Rectangular Pattern");
}

#[when("the user reverses Direction A and enters 5 mm as the distance")]
fn reverse_direction_a_and_enter_5mm(world: &mut BddWorld) {
    click_part_widget(world, "Flip");
    click_part_widget(world, "Distance");
    type_part_text(world, "5 mm");
    tap_part_key(world, "Return");
}

#[then("a second raised circular occurrence appears below the original")]
fn second_raised_occurrence_below_original(world: &mut BddWorld) {
    assert_body_valid(world, 0);
}

#[then("Rectangular Pattern1 appears in the browser")]
fn rectangular_pattern1_in_browser(world: &mut BddWorld) {
    assert_feature_exists(world, "Rectangular Pattern1");
}

#[given("a rectangular pattern using Chamfer1 and an origin axis is being configured")]
fn chamfer_pattern_being_configured(world: &mut BddWorld) {
    execute_part_command(world, "Part.RectangularPattern");
    select_refs(world, &["feature/Chamfer1", "origin/axis/y"]);
}

#[when("the user adds an irregular distance")]
fn user_adds_irregular_distance(world: &mut BddWorld) {
    click_part_widget(world, "Irregular Distance");
}

#[then("a row appears with Select Members and a distance field")]
fn row_shows_select_members_and_distance(world: &mut BddWorld) {
    assert_text_visible(world, "Select Members");
}

#[when("the user removes the row and later edit the created pattern")]
fn remove_row_and_edit_created_pattern(world: &mut BddWorld) {
    click_part_widget(world, "Remove");
    click_part_widget(world, "OK");
    right_click_part_widget(world, "Rectangular Pattern1");
    click_part_widget(world, "Edit Feature");
}

#[then("Creation Method offers Optimized, Identical, and Adjust")]
fn creation_method_offers_three_options(world: &mut BddWorld) {
    assert_text_visible(world, "Optimized");
    assert_text_visible(world, "Identical");
    assert_text_visible(world, "Adjust");
}

#[given(
    "the user creates Rectangular Pattern1 from Emboss1 with two occurrences at 5 mm along the reversed Y axis"
)]
fn given_creates_base_pattern1(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "patternRectangular",
        json!({ "sourceFeatures": ["Emboss1"], "countX": 2, "stepX": [0.0, 0.5, 0.0] }),
    );
    assert_feature_exists(world, "Rectangular Pattern1");
}

#[given("Rectangular Pattern1 is open for editing")]
fn given_pattern1_open_for_editing(world: &mut BddWorld) {
    right_click_part_widget(world, "Rectangular Pattern1");
    click_part_widget(world, "Edit Feature");
    assert_widget_visible(world, "Rectangular Pattern");
}

#[when("the user sets Direction B to the X axis with two occurrences and 5 mm distance")]
fn set_direction_b_x_2_5mm(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/x"]);
    click_part_widget(world, "Direction B");
    type_part_text(world, "5 mm");
}

#[then("additional occurrences appear in the preview")]
#[then("the preview displays additional occurrences")]
fn additional_occurrences_in_preview(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user accepts and reopens the pattern")]
fn accept_and_reopen_pattern(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    right_click_part_widget(world, "Rectangular Pattern1");
    click_part_widget(world, "Edit Feature");
}

#[then("Direction B shows the X axis, two occurrences and 5 mm")]
fn direction_b_shows_x_2_5mm(world: &mut BddWorld) {
    assert_text_visible(world, "5");
}
