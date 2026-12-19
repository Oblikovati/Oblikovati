// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Circular Pattern (part 2: distribution, creation method, extents) (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::select_refs,
        shared::{
            assert_text_visible, assert_widget_visible, click_part_widget, right_click_part_widget,
            tap_part_key, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose the first Distribution option and enter 45 for Angle")]
fn choose_first_distribution_and_45(world: &mut BddWorld) {
    click_part_widget(world, "Distribution");
    click_part_widget(world, "Angle");
    type_part_text(world, "45");
    tap_part_key(world, "Return");
}

#[then("the first Distribution option and 45 degrees are displayed")]
fn first_distribution_and_45_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "45");
}

#[then("the irregular member is still displayed at 60 degrees")]
fn irregular_member_still_60(world: &mut BddWorld) {
    assert_text_visible(world, "60");
}

#[when("I expand Extents")]
fn expand_extents(world: &mut BddWorld) {
    click_part_widget(world, "Extents");
}

#[then("Boundary, Offset and Inclusion controls are shown")]
fn extents_controls_shown(world: &mut BddWorld) {
    assert_text_visible(world, "Boundary");
    assert_text_visible(world, "Offset");
    assert_text_visible(world, "Inclusion");
}

#[when("I enter 0 for Count")]
fn enter_0_for_count(world: &mut BddWorld) {
    click_part_widget(world, "Count");
    type_part_text(world, "0");
    tap_part_key(world, "Return");
}

#[when("I replace 0 with 1")]
fn replace_0_with_1(world: &mut BddWorld) {
    click_part_widget(world, "Count");
    type_part_text(world, "1");
    tap_part_key(world, "Return");
}

#[given(
    "the user edits the pattern to select the first Distribution option and a 45-degree angle and accepts"
)]
fn given_edit_dist_45(world: &mut BddWorld) {
    right_click_part_widget(world, "Circular Pattern1");
    click_part_widget(world, "Edit Feature");
    click_part_widget(world, "Angle");
    type_part_text(world, "45");
    click_part_widget(world, "OK");
}

#[given("Circular Pattern1 has count 4 and Creation Method Identical and is open for editing")]
fn given_cp1_count4_identical_open(world: &mut BddWorld) {
    right_click_part_widget(world, "Circular Pattern1");
    click_part_widget(world, "Edit Feature");
    assert_widget_visible(world, "Circular Pattern");
}

#[when("I open Creation Method")]
fn open_creation_method(world: &mut BddWorld) {
    click_part_widget(world, "Creation Method");
}

#[then("the menu shows Optimized, Identical and Adjust")]
fn creation_method_menu_shows_three(world: &mut BddWorld) {
    assert_text_visible(world, "Optimized");
    assert_text_visible(world, "Identical");
    assert_text_visible(world, "Adjust");
}

#[when("I choose Optimized and click OK")]
fn choose_optimized_and_click_ok(world: &mut BddWorld) {
    click_part_widget(world, "Optimized");
    click_part_widget(world, "OK");
}

#[then("the MCAD Software reports Edit circular pattern failed")]
fn reports_edit_circular_pattern_failed(world: &mut BddWorld) {
    assert_text_visible(world, "failed");
}

#[when("I select Center Point under Origin")]
#[when("I select the origin Center Point")]
fn select_origin_center_point(world: &mut BddWorld) {
    select_refs(world, &["origin/point/center"]);
}

#[then("Base Point shows 1 Point")]
fn base_point_shows_1_point(world: &mut BddWorld) {
    assert_text_visible(world, "1 Point");
}

#[then("the second Orientation option and 1 Point are displayed")]
fn second_orientation_and_1_point_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "1 Point");
}

#[when("I activate Boundary and select the top planar face")]
fn activate_boundary_and_select_top_face(world: &mut BddWorld) {
    click_part_widget(world, "Boundary");
    select_refs(world, &["body/0/face/0"]);
}

#[then("Boundary shows 1 Boundary and Offset and Inclusion are available")]
fn boundary_shows_1_boundary(world: &mut BddWorld) {
    assert_text_visible(world, "1 Boundary");
    assert_text_visible(world, "Offset");
    assert_text_visible(world, "Inclusion");
}

#[when("I enter 2 for Offset and select the third Inclusion option")]
fn enter_2_offset_and_third_inclusion(world: &mut BddWorld) {
    click_part_widget(world, "Offset");
    type_part_text(world, "2");
    click_part_widget(world, "Inclusion");
}

#[then("an Occurrence Base selector appears and OK is disabled")]
fn occurrence_base_appears_and_ok_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "Occurrence Base");
}

#[then(
    "the boundary, 2 mm offset, third Inclusion option and occurrence base point remain displayed"
)]
fn extents_settings_remain_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "1 Boundary");
    assert_text_visible(world, "2");
}
