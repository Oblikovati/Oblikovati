// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Rectangular Pattern (#4305).

use crate::steps::expect;
use crate::steps::part::{
    panel,
    patterns_work_group::pattern_panel::{self, PatternPanel},
    preview_view::{self, FACE_PIXELS, PreviewArea},
};
use crate::{
    steps::{
        part::{
            patterns_work_group::ops::{assert_body_count_at_least, assert_feature_exists},
            shared::open_part_fixture,
        },
        shell::workspace_viewport_group::common::set_view_orientation,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::FRONT_VIEW_ORIENTATION;

pub(super) const PANEL: PatternPanel = PatternPanel {
    command: "Pattern.Rectangular",
    title: "Rectangular Pattern",
};
pub(super) const PATTERN: &str = "RectangularPattern1";
const DIRECTION_A: &str = "Direction 1 (default: X axis)";
const DIRECTION_B: &str = "Direction 2 (default: Y axis)";
pub(super) const MEMBER_DISTANCE: &str = "Member Distance";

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
    // Chamfer1 goes along the full edge parallel to Y, thus a copy along Y cuts nothing (#4405).
    set_direction_a(world, "X Axis");
}

fn set_direction_a(world: &mut BddWorld, axis: &str) {
    panel::pick_row(world, DIRECTION_A, axis);
    panel::field_holds(world, DIRECTION_A, "1/1");
    // The default of 10 mm is outside the small block of this part.
    panel::enter(world, "Direction 1 Spacing", "5 mm");
}

#[then("a patterned occurrence and direction indicator are previewed")]
fn patterned_occurrence_and_direction_previewed(world: &mut BddWorld) {
    pattern_panel::previewed(world);
}

#[then("OK becomes available")]
fn ok_becomes_available(world: &mut BddWorld) {
    if world.area == Some(crate::BddArea::Sketch) {
        crate::steps::sketch::assertions::assert_sketch_entities(world, 1);
        return;
    }
    expect::widget_enabled(world, &["OK"], true);
}

#[given("Rectangular Pattern is open with Emboss1 selected and two occurrences along the Y axis")]
fn pattern_open_emboss_two_along_y(world: &mut BddWorld) {
    PANEL.open_on(world, "Emboss1");
    set_direction_a(world, "Y Axis");
    panel::field_holds(world, "Direction 1 Count", "2");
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
    // The edge of Chamfer1 is parallel to the Y axis. A copy along Y is in the air and removes
    // nothing, thus the application refuses it; a copy along X cuts the front of the block.
    panel::pick_row(world, DIRECTION_A, "X Axis");
    panel::field_holds(world, DIRECTION_A, "1/1");
}

#[when("the user adds an irregular distance")]
fn user_adds_irregular_distance(world: &mut BddWorld) {
    pattern_panel::add_irregular(world, "Irregular Distance 1", MEMBER_DISTANCE);
}

#[then("a row appears with Select Members and a distance field")]
fn row_shows_select_members_and_distance(world: &mut BddWorld) {
    expect::text_shown(world, &["Select Members"]);
    panel::reveal(world, MEMBER_DISTANCE);
    expect::label_shown(world, MEMBER_DISTANCE);
}

#[when("the user removes the row and later edit the created pattern")]
fn remove_row_and_edit_created_pattern(world: &mut BddWorld) {
    pattern_panel::remove_row(world, "> Select Members");
    expect::text_absent(world, &["Select Members"]);
    PANEL.accept_and_reopen(world, PATTERN);
}

#[then("Creation Method offers Optimized, Identical, and Adjust")]
fn creation_method_offers_three_options(world: &mut BddWorld) {
    pattern_panel::open_creation_methods(world);
    pattern_panel::creation_methods_shown(world);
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
pub(super) fn given_pattern1_open_for_editing(world: &mut BddWorld) {
    panel::reopen(world, PATTERN, PANEL.title);
}

/// The discs are on the front of the block. The panel can hide them in the first view, and two
/// previews are only comparable from the same side.
pub(super) fn look_at_the_source(world: &BddWorld) {
    set_view_orientation(world, FRONT_VIEW_ORIENTATION);
}

#[when("the user sets Direction B to the X axis with two occurrences and 5 mm distance")]
pub(super) fn set_direction_b_x_2_5mm(world: &mut BddWorld) {
    look_at_the_source(world);
    // The occurrences of the saved pattern are no part of the preview of its change.
    pattern_panel::remember_preview(world);
    panel::pick_row(world, DIRECTION_B, "X Axis");
    panel::enter(world, "Direction 2 Count", "2");
    panel::enter(world, "Direction 2 Spacing", "5 mm");
}

#[then("additional occurrences appear in the preview")]
#[then("the preview displays additional occurrences")]
fn additional_occurrences_in_preview(world: &mut BddWorld) {
    let [before, ..] = world.part.last_preview.expect("the preview before");
    let has_more = |now: &PreviewArea| now.pixels > before + FACE_PIXELS;
    preview_view::wait_until(world, "more occurrences", has_more);
}

#[when("the user accepts and reopens the pattern")]
fn accept_and_reopen_pattern(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_sketch_driven = nodes
        .iter()
        .any(|n| n.name == "Sketch Driven Pattern" || n.name == "Edit Sketch Driven Pattern");
    if is_sketch_driven {
        panel::accept(world, "Sketch Driven Pattern");
        panel::healthy(world, "Sketch Driven Pattern1");
        panel::reopen(world, "Sketch Driven Pattern1", "Sketch Driven Pattern");
    } else {
        PANEL.accept_and_reopen(world, PATTERN);
    }
}

#[then("Direction B shows the X axis, two occurrences and 5 mm")]
fn direction_b_shows_x_2_5mm(world: &mut BddWorld) {
    direction_b_shows_two(world);
    pattern_panel::made_discs(world, PATTERN, 4);
}

pub(super) fn direction_b_shows_two(world: &mut BddWorld) {
    panel::field_holds(world, DIRECTION_B, "1/1");
    panel::field_holds(world, "Direction 2 Count", "2");
    panel::field_holds(world, "Direction 2 Spacing", "5 mm");
}
