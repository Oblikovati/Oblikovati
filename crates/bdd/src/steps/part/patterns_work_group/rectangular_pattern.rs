// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Rectangular Pattern (#4305).

use crate::steps::expect;
use crate::steps::part::{
    panel,
    patterns_work_group::pattern_panel::{self, PatternPanel},
    preview_view,
};
use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_body_count_at_least, assert_feature_exists},
        shared::{
            assert_text_visible, click_part_widget, open_part_fixture, right_click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const PANEL: PatternPanel = PatternPanel {
    command: "Part.RectangularPattern",
    title: "Rectangular Pattern",
};
const PATTERN: &str = "RectangularPattern1";
const DIRECTION_A: &str = "Direction 1 (default: X axis)";
const DIRECTION_B: &str = "Direction 2 (default: Y axis)";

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
    PANEL.open_on(world, "Emboss1");
}

#[when("the user opens Rectangular Pattern and selects Chamfer1")]
fn open_pattern_select_chamfer1(world: &mut BddWorld) {
    PANEL.open_on(world, "Chamfer1");
}

#[then("the input selector shows 1 Feature")]
fn input_selector_shows_one_feature(world: &mut BddWorld) {
    pattern_panel::one_source(world);
}

#[when("the user selects an origin axis for Direction A")]
fn select_origin_axis_direction_a(world: &mut BddWorld) {
    panel::pick_row(world, DIRECTION_A, "Y Axis");
    expect::field_value(world, DIRECTION_A, "1/1");
    // The default of 10 mm is outside the small block of this part.
    panel::enter(world, "Direction 1 Spacing", "5 mm");
}

#[then("a patterned occurrence and direction indicator are previewed")]
fn patterned_occurrence_and_direction_previewed(world: &mut BddWorld) {
    pattern_panel::previewed(world);
}

#[then("OK becomes available")]
fn ok_becomes_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[given("Rectangular Pattern is open with Emboss1 selected and two occurrences along the Y axis")]
fn pattern_open_emboss_two_along_y(world: &mut BddWorld) {
    PANEL.open_on(world, "Emboss1");
    select_origin_axis_direction_a(world);
    expect::field_value(world, "Direction 1 Count", "2");
}

#[when("the user reverses Direction A and enters 5 mm as the distance")]
fn reverse_direction_a_and_enter_5mm(world: &mut BddWorld) {
    panel::press(world, "Reverse Direction 1", "check box");
    panel::enter(world, "Direction 1 Spacing", "5 mm");
}

#[then("a second raised circular occurrence appears below the original")]
fn second_raised_occurrence_below_original(world: &mut BddWorld) {
    pattern_panel::made_discs(world, PATTERN, 2);
    pattern_panel::discs_apart_along_y(world, 0.5);
}

#[then("Rectangular Pattern1 appears in the browser")]
fn rectangular_pattern1_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &[PATTERN], true);
}

#[given("a rectangular pattern using Chamfer1 and an origin axis is being configured")]
fn chamfer_pattern_being_configured(world: &mut BddWorld) {
    PANEL.open_on(world, "Chamfer1");
    select_origin_axis_direction_a(world);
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
    pattern_open_emboss_two_along_y(world);
    reverse_direction_a_and_enter_5mm(world);
    panel::accept(world, PANEL.title);
    second_raised_occurrence_below_original(world);
}

#[given("Rectangular Pattern1 is open for editing")]
fn given_pattern1_open_for_editing(world: &mut BddWorld) {
    panel::reopen(world, PATTERN, PANEL.title);
}

#[when("the user sets Direction B to the X axis with two occurrences and 5 mm distance")]
fn set_direction_b_x_2_5mm(world: &mut BddWorld) {
    // The occurrences of the saved pattern are no part of the preview of its change.
    world.part.last_preview = Some(preview_view::shown(world).numbers());
    panel::pick_row(world, DIRECTION_B, "X Axis");
    panel::enter(world, "Direction 2 Count", "2");
    panel::enter(world, "Direction 2 Spacing", "5 mm");
}

#[then("additional occurrences appear in the preview")]
#[then("the preview displays additional occurrences")]
fn additional_occurrences_in_preview(world: &mut BddWorld) {
    let [before, ..] = world.part.last_preview.expect("the preview before");
    preview_view::wait_until(world, "more occurrences", |now| now.pixels > before);
}

#[when("the user accepts and reopens the pattern")]
fn accept_and_reopen_pattern(world: &mut BddWorld) {
    PANEL.accept_and_reopen(world, PATTERN);
}

#[then("Direction B shows the X axis, two occurrences and 5 mm")]
fn direction_b_shows_x_2_5mm(world: &mut BddWorld) {
    expect::field_value(world, DIRECTION_B, "1/1");
    expect::field_value(world, "Direction 2 Count", "2");
    expect::field_value(world, "Direction 2 Spacing", "5 mm");
    pattern_panel::made_discs(world, PATTERN, 4);
}
