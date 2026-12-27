// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Circular Pattern (#4305).

use crate::steps::{
    expect,
    part::{
        panel,
        patterns_work_group::pattern_panel::{self, PatternPanel},
        preview_view,
    },
};
use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_body_count_at_least, assert_feature_exists},
        shared::tap_part_key,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

pub(super) const PANEL: PatternPanel = PatternPanel {
    command: "Part.CircularPattern",
    title: "Circular Pattern",
};
const PATTERN: &str = "CircularPattern1";
const AXIS: &str = "Rotation Axis";
pub(super) const BASE_POINT: &str = "Base Point";
const MEMBER_ANGLE: &str = "Member Angle";
pub(super) const COUNT: &str = "Placement Count";

#[given(
    "the centered solid block has a saved 1 mm raised Emboss1 from the circular profile on the top face"
)]
fn verify_centered_emboss_seed(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
    assert_feature_exists(world, "Emboss1");
}

#[when("I open Circular Pattern and select Emboss1")]
fn open_cp_and_select_emboss1(world: &mut BddWorld) {
    PANEL.open_on(world, "Emboss1");
}

#[then("the panel shows 1 Feature")]
fn panel_shows_1_feature(world: &mut BddWorld) {
    pattern_panel::one_source(world);
}

#[when("I select the origin Y axis")]
fn select_origin_y_axis(world: &mut BddWorld) {
    panel::pick_row(world, AXIS, "Y Axis");
}

#[then("the panel shows that axis, a circular preview appears, and OK is enabled")]
fn panel_shows_axis_preview_and_ok(world: &mut BddWorld) {
    panel::field_holds(world, AXIS, "1/1");
    pattern_panel::previewed(world);
}

#[given(
    "Circular Pattern is open with Emboss1 selected around the origin Y axis and a 360 degree distribution"
)]
fn cp_open_with_emboss1_y_360(world: &mut BddWorld) {
    PANEL.open_on(world, "Emboss1");
    select_origin_y_axis(world);
    panel::field_holds(world, "Placement Angle", "360 deg");
}

#[when("I enter a count of 4 and press Enter")]
fn enter_count_4_and_press_enter(world: &mut BddWorld) {
    panel::enter(world, COUNT, "4");
    tap_part_key(world, "Return");
}

#[then("Circular Pattern1 appears in the browser")]
fn circular_pattern1_appears(world: &mut BddWorld) {
    pattern_panel::made_discs(world, PATTERN, 4);
}

#[then("a new raised circular occurrence is visible on an adjacent face")]
fn new_raised_occurrence_visible_on_adjacent_face(world: &mut BddWorld) {
    // Four turns of 90 degrees put one disc on each of the four sides around the axis.
    let discs = pattern_panel::raised_discs(world);
    let on_side = |side: [f64; 3]| discs.iter().any(|disc| disc.points_to(side));
    let sides = [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ];
    assert!(sides.into_iter().all(on_side), "raised discs {discs:?}");
}

#[given("I open Circular Pattern properties")]
fn given_open_cp_properties(world: &mut BddWorld) {
    PANEL.open_empty(world);
}

#[when("I select the second Orientation option")]
fn select_second_orientation_option(world: &mut BddWorld) {
    panel::choose(world, "Orientation", "Fixed");
}

#[then("a Base Point selector appears")]
fn base_point_selector_appears(world: &mut BddWorld) {
    panel::field_holds(world, BASE_POINT, "0/1");
}

#[when("I add an irregular angle")]
fn add_irregular_angle(world: &mut BddWorld) {
    pattern_panel::add_irregular(world, "Irregular Angle", MEMBER_ANGLE);
}

#[then("a row appears with Select Members and an angle field")]
fn irregular_row_appears_with_select_members(world: &mut BddWorld) {
    expect::text_shown(world, &["Select Members"]);
    panel::reveal(world, MEMBER_ANGLE);
    expect::label_shown(world, MEMBER_ANGLE);
}

#[given(
    "the user creates Circular Pattern1 from Emboss1 around the Y axis with four occurrences over 360 degrees"
)]
fn given_create_cp1_four_360(world: &mut BddWorld) {
    cp_open_with_emboss1_y_360(world);
    enter_count_4_and_press_enter(world);
    circular_pattern1_appears(world);
}

#[given("Circular Pattern1 is open for editing")]
#[given("Circular Pattern1 is open for editing with the first Orientation option selected")]
#[given("Circular Pattern1 is open for editing with no Extents boundary")]
pub(super) fn given_cp1_open_for_editing(world: &mut BddWorld) {
    panel::reopen(world, PATTERN, PANEL.title);
}

#[when("I add an Irregular Angle row and select a preview occurrence")]
fn add_irregular_row_and_select_preview(world: &mut BddWorld) {
    add_irregular_angle(world);
    // The source is on the front, and the axis turns the next occurrence to the right side.
    let discs = pattern_panel::raised_discs(world);
    let next = discs.iter().find(|disc| disc.points_to([1.0, 0.0, 0.0]));
    let next = next.unwrap_or_else(|| panic!("discs {discs:?}: expected one on the right side"));
    pattern_panel::select_member(world, next);
}

#[then("the row shows 1 Member and 90 degrees")]
fn row_shows_1_member_and_90(world: &mut BddWorld) {
    pattern_panel::one_member(world, MEMBER_ANGLE, "90 deg");
}

#[when("I replace the angle with 60 degrees")]
fn replace_angle_with_60(world: &mut BddWorld) {
    pattern_panel::remember_preview(world);
    panel::enter(world, MEMBER_ANGLE, "60 deg");
}

#[then("the selected occurrence moves in the preview")]
fn selected_occurrence_moves(world: &mut BddWorld) {
    let before = world.part.last_preview.expect("the preview before");
    let has_moved = |now: &preview_view::PreviewArea| now.numbers() != before;
    preview_view::wait_until(world, "a moved occurrence", has_moved);
    preview_view::shown_on_a_side(world);
}

#[when("I accept and reopen the pattern")]
fn accept_and_reopen_pattern(world: &mut BddWorld) {
    PANEL.accept_and_reopen(world, PATTERN);
}

#[then("the irregular row shows 1 Member and 60 degrees")]
#[then("the irregular member is still displayed at 60 degrees")]
fn irregular_row_shows_1_member_60(world: &mut BddWorld) {
    pattern_panel::one_member(world, MEMBER_ANGLE, "60 deg");
}

#[given(
    "the user edits Circular Pattern1 to add an irregular member at 60 degrees and accepts the edit"
)]
#[given("the user edits the pattern to add one irregular member at 60 degrees and accepts")]
fn given_edit_add_irregular_60(world: &mut BddWorld) {
    given_cp1_open_for_editing(world);
    add_irregular_row_and_select_preview(world);
    panel::enter(world, MEMBER_ANGLE, "60 deg");
    accept(world);
}

pub(super) fn accept(world: &mut BddWorld) {
    panel::accept(world, PANEL.title);
    panel::healthy(world, PATTERN);
}
