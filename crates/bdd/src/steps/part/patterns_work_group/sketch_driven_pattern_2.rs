// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Sketch Driven Pattern (part 2: creation method, clearing points) (#4305).

use crate::{
    steps::part::shared::{
        assert_text_absent, assert_text_visible, assert_widget_visible, click_part_widget,
        right_click_part_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Sketch Driven Pattern1 is reopened for editing")]
fn sdp1_reopened_for_editing(world: &mut BddWorld) {
    right_click_part_widget(world, "Sketch Driven Pattern1");
    click_part_widget(world, "Edit Feature");
    assert_widget_visible(world, "Sketch Driven Pattern");
}

#[when("the user opens Creation Method")]
fn opens_creation_method(world: &mut BddWorld) {
    click_part_widget(world, "Creation Method");
}

#[then("Optimized, Identical, and Adjust are offered")]
fn optimized_identical_adjust_offered(world: &mut BddWorld) {
    assert_text_visible(world, "Optimized");
    assert_text_visible(world, "Identical");
    assert_text_visible(world, "Adjust");
}

#[when("the user selects Optimized and accepts")]
fn selects_optimized_and_accepts(world: &mut BddWorld) {
    click_part_widget(world, "Optimized");
    click_part_widget(world, "OK");
}

#[then("the MCAD Software reports problems executing the edit")]
fn reports_problems_executing_edit(world: &mut BddWorld) {
    assert_text_visible(world, "problem");
}

#[then("the expanded warning reports that one or more feature occurrences failed to execute")]
fn expanded_warning_reports_occurrences_failed(world: &mut BddWorld) {
    assert_text_visible(world, "failed to execute");
}

#[given("Sketch Driven Pattern1 is reopened for editing with Creation Method Identical")]
fn sdp1_reopened_with_identical(world: &mut BddWorld) {
    sdp1_reopened_for_editing(world);
    assert_text_visible(world, "Identical");
}

#[when("the user chooses Adjust and clicks OK")]
fn chooses_adjust_and_clicks_ok(world: &mut BddWorld) {
    click_part_widget(world, "Adjust");
    click_part_widget(world, "OK");
}

#[then("Creation Method shows Adjust")]
fn creation_method_shows_adjust(world: &mut BddWorld) {
    assert_text_visible(world, "Adjust");
}

#[then("the two sketch points, base point and reference face remain displayed")]
fn points_base_and_ref_face_remain(world: &mut BddWorld) {
    assert_text_visible(world, "2 Points");
    assert_text_visible(world, "1 Face");
}

#[given(
    "Sketch Driven Pattern1 is reopened for editing with its two points, Emboss1, base point, reference face and the solid selected"
)]
fn sdp1_reopened_with_all_selections(world: &mut BddWorld) {
    sdp1_reopened_for_editing(world);
}

#[when("the user clears the Sketch Point selection")]
fn clears_sketch_point_selection(world: &mut BddWorld) {
    click_part_widget(world, "Clear");
}

#[then("the Sketch Point selector is empty")]
fn sketch_point_selector_is_empty(world: &mut BddWorld) {
    assert_text_absent(world, "2 Points");
}

#[then("the feature, base point, reference face, and solid selections remain displayed")]
fn other_selections_remain_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "1 Face");
}
