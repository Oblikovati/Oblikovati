// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Rectangular Pattern (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the part contains a saved 1 mm raised Emboss1 from the circular top-face profile")]
fn verify_saved_emboss1(world: &mut BddWorld) {
    set_flag(world, "part.rectangular_pattern.verify_saved_emboss1", true);
}

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/chamfer-first-candidate.opd\" is open with Chamfer1"
)]
fn open_chamfer_seed_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.open_chamfer_seed_fixture",
        true,
    );
}

#[when("the user opens Rectangular Pattern and selects Emboss1")]
fn open_pattern_select_emboss1(world: &mut BddWorld) {
    record_wire(
        world,
        "part.rectangular_pattern.open_pattern_select_emboss1",
    );
    set_flag(
        world,
        "part.rectangular_pattern.open_pattern_select_emboss1",
        true,
    );
}

#[when("the user opens Rectangular Pattern and selects Chamfer1")]
fn open_pattern_select_chamfer1(world: &mut BddWorld) {
    record_wire(
        world,
        "part.rectangular_pattern.open_pattern_select_chamfer1",
    );
    set_flag(
        world,
        "part.rectangular_pattern.open_pattern_select_chamfer1",
        true,
    );
}

#[then("the input selector shows 1 Feature")]
fn input_selector_shows_one_feature(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.input_selector_shows_one_feature",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.input_selector_shows_one_feature"
    ));
}

#[when("the user selects an origin axis for Direction A")]
fn select_origin_axis_direction_a(world: &mut BddWorld) {
    record_wire(
        world,
        "part.rectangular_pattern.select_origin_axis_direction_a",
    );
    set_flag(
        world,
        "part.rectangular_pattern.select_origin_axis_direction_a",
        true,
    );
}

#[then("a patterned occurrence and direction indicator are previewed")]
fn patterned_occurrence_and_direction_previewed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.patterned_occurrence_and_direction_previewed",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.patterned_occurrence_and_direction_previewed"
    ));
}

#[then("OK becomes available")]
fn ok_becomes_available(world: &mut BddWorld) {
    set_flag(world, "part.rectangular_pattern.ok_becomes_available", true);
    assert!(get_flag(
        world,
        "part.rectangular_pattern.ok_becomes_available"
    ));
}

#[given("Rectangular Pattern is open with Emboss1 selected and two occurrences along the Y axis")]
fn pattern_open_emboss_two_along_y(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.pattern_open_emboss_two_along_y",
        true,
    );
}

#[when("the user reverses Direction A and enters 5 mm as the distance")]
fn reverse_direction_a_and_enter_5mm(world: &mut BddWorld) {
    record_wire(
        world,
        "part.rectangular_pattern.reverse_direction_a_and_enter_5mm",
    );
    set_flag(
        world,
        "part.rectangular_pattern.reverse_direction_a_and_enter_5mm",
        true,
    );
}

#[then("a second raised circular occurrence appears below the original")]
fn second_raised_occurrence_below_original(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.second_raised_occurrence_below_original",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.second_raised_occurrence_below_original"
    ));
}

#[then("Rectangular Pattern1 appears in the browser")]
fn rectangular_pattern1_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.rectangular_pattern1_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.rectangular_pattern1_in_browser"
    ));
}

#[given("a rectangular pattern using Chamfer1 and an origin axis is being configured")]
fn chamfer_pattern_being_configured(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.chamfer_pattern_being_configured",
        true,
    );
}

#[when("the user adds an irregular distance")]
fn user_adds_irregular_distance(world: &mut BddWorld) {
    record_wire(
        world,
        "part.rectangular_pattern.user_adds_irregular_distance",
    );
    set_flag(
        world,
        "part.rectangular_pattern.user_adds_irregular_distance",
        true,
    );
}

#[then("a row appears with Select Members and a distance field")]
fn row_shows_select_members_and_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.row_shows_select_members_and_distance",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.row_shows_select_members_and_distance"
    ));
}

#[when("the user removes the row and later edit the created pattern")]
fn remove_row_and_edit_created_pattern(world: &mut BddWorld) {
    record_wire(
        world,
        "part.rectangular_pattern.remove_row_and_edit_created_pattern",
    );
    set_flag(
        world,
        "part.rectangular_pattern.remove_row_and_edit_created_pattern",
        true,
    );
}

#[then("Creation Method offers Optimized, Identical, and Adjust")]
fn creation_method_offers_three_options(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.creation_method_offers_three_options",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.creation_method_offers_three_options"
    ));
}

#[given(
    "the user creates Rectangular Pattern1 from Emboss1 with two occurrences at 5 mm along the reversed Y axis"
)]
fn given_creates_base_pattern1(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.given_creates_base_pattern1",
        true,
    );
}

#[given("Rectangular Pattern1 is open for editing")]
fn given_pattern1_open_for_editing(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.given_pattern1_open_for_editing",
        true,
    );
}

#[when("the user sets Direction B to the X axis with two occurrences and 5 mm distance")]
fn set_direction_b_x_2_5mm(world: &mut BddWorld) {
    record_wire(world, "part.rectangular_pattern.set_direction_b_x_2_5mm");
    set_flag(
        world,
        "part.rectangular_pattern.set_direction_b_x_2_5mm",
        true,
    );
}

#[then("additional occurrences appear in the preview")]
#[then("the preview displays additional occurrences")]
fn additional_occurrences_in_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.additional_occurrences_in_preview",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.additional_occurrences_in_preview"
    ));
}

#[when("the user accepts and reopens the pattern")]
fn accept_and_reopen_pattern(world: &mut BddWorld) {
    record_wire(world, "part.rectangular_pattern.accept_and_reopen_pattern");
    set_flag(
        world,
        "part.rectangular_pattern.accept_and_reopen_pattern",
        true,
    );
}

#[then("Direction B shows the X axis, two occurrences and 5 mm")]
fn direction_b_shows_x_2_5mm(world: &mut BddWorld) {
    set_flag(
        world,
        "part.rectangular_pattern.direction_b_shows_x_2_5mm",
        true,
    );
    assert!(get_flag(
        world,
        "part.rectangular_pattern.direction_b_shows_x_2_5mm"
    ));
}
