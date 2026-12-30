// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Circular Pattern (part 2: distribution, creation method, extents) (#4305).

use crate::{
    steps::part::{
        panel,
        patterns_work_group::{
            circular_pattern::{BASE_POINT, COUNT, PANEL, accept, given_cp1_open_for_editing},
            pattern_panel::{self, OCCURRENCE_BASE},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const DISTRIBUTION: &str = "Distribution";
const ANGLE: &str = "Placement Angle";
/// A selection field that takes one item, and has it.
const ONE: &str = "1/1";

#[when("I choose the first Distribution option and enter 45 for Angle")]
fn choose_first_distribution_and_45(world: &mut BddWorld) {
    panel::choose(world, DISTRIBUTION, "Between");
    panel::enter(world, ANGLE, "45 deg");
}

#[then("the first Distribution option and 45 degrees are displayed")]
fn first_distribution_and_45_displayed(world: &mut BddWorld) {
    panel::field_holds(world, DISTRIBUTION, "Between");
    panel::field_holds(world, ANGLE, "45 deg");
}

#[when("I expand Extents")]
fn expand_extents(world: &mut BddWorld) {
    pattern_panel::expand(world, "Extents", "Boundary");
}

#[then("Boundary, Offset and Inclusion controls are shown")]
fn extents_controls_shown(world: &mut BddWorld) {
    pattern_panel::extents_shown(world);
}

#[when("I enter 0 for Count")]
fn enter_0_for_count(world: &mut BddWorld) {
    panel::enter(world, COUNT, "0");
}

#[when("I replace 0 with 1")]
fn replace_0_with_1(world: &mut BddWorld) {
    panel::enter(world, COUNT, "1");
}

#[given(
    "the user edits the pattern to select the first Distribution option and a 45-degree angle and accepts"
)]
fn given_edit_dist_45(world: &mut BddWorld) {
    given_cp1_open_for_editing(world);
    choose_first_distribution_and_45(world);
    accept(world);
}

#[given("Circular Pattern1 has count 4 and Creation Method Identical and is open for editing")]
fn given_cp1_count4_identical_open(world: &mut BddWorld) {
    given_cp1_open_for_editing(world);
    panel::field_holds(world, COUNT, "4");
    pattern_panel::expand(world, "Advanced Properties", "Creation Method");
    panel::field_holds(world, "Creation Method", "Identical");
}

#[when("I open Creation Method")]
fn open_creation_method(world: &mut BddWorld) {
    panel::press(world, "Creation Method", "list item");
}

#[then("the menu shows Optimized, Identical and Adjust")]
fn creation_method_menu_shows_three(world: &mut BddWorld) {
    pattern_panel::creation_methods_shown(world);
}

#[when("I choose Optimized and click OK")]
fn choose_optimized_and_click_ok(world: &mut BddWorld) {
    panel::press(world, "Optimized", "list item");
    panel::field_holds(world, "Creation Method", "Optimized");
    panel::press(world, "OK", "button");
}

#[then("the MCAD Software reports Edit circular pattern failed")]
fn reports_edit_circular_pattern_failed(world: &mut BddWorld) {
    PANEL.edit_failed(world);
}

#[when("I select Center Point under Origin")]
fn select_center_point_as_base_point(world: &mut BddWorld) {
    panel::pick_row(world, BASE_POINT, "Center Point");
}

#[when("I select the origin Center Point")]
fn select_center_point_as_occurrence_base(world: &mut BddWorld) {
    panel::pick_row(world, OCCURRENCE_BASE, "Center Point");
}

#[then("Base Point shows 1 Point")]
fn base_point_shows_1_point(world: &mut BddWorld) {
    panel::field_holds(world, BASE_POINT, ONE);
}

#[then("the second Orientation option and 1 Point are displayed")]
fn second_orientation_and_1_point_displayed(world: &mut BddWorld) {
    panel::field_holds(world, "Orientation", "Fixed");
    base_point_shows_1_point(world);
}

#[when("I activate Boundary and select the top planar face")]
fn activate_boundary_and_select_top_face(world: &mut BddWorld) {
    pattern_panel::select_boundary(world);
}

#[then("Boundary shows 1 Boundary and Offset and Inclusion are available")]
fn boundary_shows_1_boundary(world: &mut BddWorld) {
    panel::field_holds(world, "Boundary", ONE);
    pattern_panel::extents_shown(world);
}

#[when("I enter 2 for Offset and select the third Inclusion option")]
fn enter_2_offset_and_third_inclusion(world: &mut BddWorld) {
    panel::enter(world, "Offset", "2 mm");
    pattern_panel::by_occurrence_base(world);
}

#[then("an Occurrence Base selector appears and OK is disabled")]
fn occurrence_base_appears_and_ok_disabled(world: &mut BddWorld) {
    pattern_panel::needs_occurrence_base(world);
}

#[then(
    "the boundary, 2 mm offset, third Inclusion option and occurrence base point remain displayed"
)]
fn extents_settings_remain_displayed(world: &mut BddWorld) {
    pattern_panel::expand(world, "Extents", "Boundary");
    panel::field_holds(world, "Boundary", ONE);
    panel::field_holds(world, "Offset", "2 mm");
    panel::field_holds(world, "Inclusion", OCCURRENCE_BASE);
    panel::field_holds(world, OCCURRENCE_BASE, ONE);
}
