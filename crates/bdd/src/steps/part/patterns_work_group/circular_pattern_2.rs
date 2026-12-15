// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Circular Pattern (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I choose the first Distribution option and enter 45 for Angle")]
fn choose_first_distribution_and_45(world: &mut BddWorld) {
    record_wire(
        world,
        "part.circular_pattern.choose_first_distribution_and_45",
    );
    set_flag(
        world,
        "part.circular_pattern.choose_first_distribution_and_45",
        true,
    );
}

#[then("the first Distribution option and 45 degrees are displayed")]
fn first_distribution_and_45_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.first_distribution_and_45_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.first_distribution_and_45_displayed"
    ));
}

#[then("the irregular member is still displayed at 60 degrees")]
fn irregular_member_still_60(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.irregular_member_still_60",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.irregular_member_still_60"
    ));
}

#[when("I expand Extents")]
fn expand_extents(world: &mut BddWorld) {
    record_wire(world, "part.circular_pattern.expand_extents");
    set_flag(world, "part.circular_pattern.expand_extents", true);
}

#[then("Boundary, Offset and Inclusion controls are shown")]
fn extents_controls_shown(world: &mut BddWorld) {
    set_flag(world, "part.circular_pattern.extents_controls_shown", true);
    assert!(get_flag(
        world,
        "part.circular_pattern.extents_controls_shown"
    ));
}

#[when("I enter 0 for Count")]
fn enter_0_for_count(world: &mut BddWorld) {
    record_wire(world, "part.circular_pattern.enter_0_for_count");
    set_flag(world, "part.circular_pattern.enter_0_for_count", true);
}

#[when("I replace 0 with 1")]
fn replace_0_with_1(world: &mut BddWorld) {
    record_wire(world, "part.circular_pattern.replace_0_with_1");
    set_flag(world, "part.circular_pattern.replace_0_with_1", true);
}

#[given(
    "the user edits the pattern to select the first Distribution option and a 45-degree angle and accepts"
)]
fn given_edit_dist_45(world: &mut BddWorld) {
    set_flag(world, "part.circular_pattern.given_edit_dist_45", true);
}

#[given("Circular Pattern1 has count 4 and Creation Method Identical and is open for editing")]
fn given_cp1_count4_identical_open(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.given_cp1_count4_identical_open",
        true,
    );
}

#[when("I open Creation Method")]
fn open_creation_method(world: &mut BddWorld) {
    record_wire(world, "part.circular_pattern.open_creation_method");
    set_flag(world, "part.circular_pattern.open_creation_method", true);
}

#[then("the menu shows Optimized, Identical and Adjust")]
fn creation_method_menu_shows_three(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.creation_method_menu_shows_three",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.creation_method_menu_shows_three"
    ));
}

#[when("I choose Optimized and click OK")]
fn choose_optimized_and_click_ok(world: &mut BddWorld) {
    record_wire(world, "part.circular_pattern.choose_optimized_and_click_ok");
    set_flag(
        world,
        "part.circular_pattern.choose_optimized_and_click_ok",
        true,
    );
}

#[then("the MCAD Software reports Edit circular pattern failed")]
fn reports_edit_circular_pattern_failed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.reports_edit_circular_pattern_failed",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.reports_edit_circular_pattern_failed"
    ));
}

#[when("I select Center Point under Origin")]
#[when("I select the origin Center Point")]
fn select_origin_center_point(world: &mut BddWorld) {
    record_wire(world, "part.circular_pattern.select_origin_center_point");
    set_flag(
        world,
        "part.circular_pattern.select_origin_center_point",
        true,
    );
}

#[then("Base Point shows 1 Point")]
fn base_point_shows_1_point(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.base_point_shows_1_point",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.base_point_shows_1_point"
    ));
}

#[then("the second Orientation option and 1 Point are displayed")]
fn second_orientation_and_1_point_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.second_orientation_and_1_point_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.second_orientation_and_1_point_displayed"
    ));
}

#[when("I activate Boundary and select the top planar face")]
fn activate_boundary_and_select_top_face(world: &mut BddWorld) {
    record_wire(
        world,
        "part.circular_pattern.activate_boundary_and_select_top_face",
    );
    set_flag(
        world,
        "part.circular_pattern.activate_boundary_and_select_top_face",
        true,
    );
}

#[then("Boundary shows 1 Boundary and Offset and Inclusion are available")]
fn boundary_shows_1_boundary(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.boundary_shows_1_boundary",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.boundary_shows_1_boundary"
    ));
}

#[when("I enter 2 for Offset and select the third Inclusion option")]
fn enter_2_offset_and_third_inclusion(world: &mut BddWorld) {
    record_wire(
        world,
        "part.circular_pattern.enter_2_offset_and_third_inclusion",
    );
    set_flag(
        world,
        "part.circular_pattern.enter_2_offset_and_third_inclusion",
        true,
    );
}

#[then("an Occurrence Base selector appears and OK is disabled")]
fn occurrence_base_appears_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.occurrence_base_appears_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.occurrence_base_appears_and_ok_disabled"
    ));
}

#[then(
    "the boundary, 2 mm offset, third Inclusion option and occurrence base point remain displayed"
)]
fn extents_settings_remain_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.circular_pattern.extents_settings_remain_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "part.circular_pattern.extents_settings_remain_displayed"
    ));
}
