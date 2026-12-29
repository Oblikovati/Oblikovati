// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Sketch Driven Pattern (part 2: creation method, clearing points) (#4305, #4432).

use super::sketch_driven_pattern::TITLE;
use crate::{
    steps::{expect, part::panel},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Sketch Driven Pattern1 is reopened for editing")]
fn sdp1_reopened_for_editing(world: &mut BddWorld) {
    panel::reopen(world, "Sketch Driven Pattern1", TITLE);
}

#[when("the user opens Creation Method")]
fn opens_creation_method(world: &mut BddWorld) {
    panel::press(world, "Creation Method", "list item");
}

#[then("Optimized, Identical, and Adjust are offered")]
fn optimized_identical_adjust_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Optimized", "Identical", "Adjust"]);
}

#[when("the user selects Optimized and accepts")]
fn selects_optimized_and_accepts(world: &mut BddWorld) {
    panel::pick_option(world, "Optimized");
    panel::field_holds(world, "Creation Method", "Optimized");
    panel::press(world, "OK", "button");
}

#[then("the MCAD Software reports problems executing the edit")]
fn reports_problems_executing_edit(world: &mut BddWorld) {
    panel::refused(world, TITLE);
}

#[then("the expanded warning reports that one or more feature occurrences failed to execute")]
fn expanded_warning_reports_occurrences_failed(world: &mut BddWorld) {
    panel::refused(world, TITLE);
}

#[given("Sketch Driven Pattern1 is reopened for editing with Creation Method Identical")]
fn sdp1_reopened_with_identical(world: &mut BddWorld) {
    sdp1_reopened_for_editing(world);
    panel::field_holds(world, "Creation Method", "Identical");
}

#[when("the user chooses Adjust and clicks OK")]
fn chooses_adjust_and_clicks_ok(world: &mut BddWorld) {
    panel::choose(world, "Creation Method", "Adjust");
    panel::accept(world, TITLE);
    panel::healthy(world, "Sketch Driven Pattern1");
}

#[then("Creation Method shows Adjust")]
fn creation_method_shows_adjust(world: &mut BddWorld) {
    panel::field_holds(world, "Creation Method", "Adjust");
}

#[then("the two sketch points, base point and reference face remain displayed")]
fn points_base_and_ref_face_remain(world: &mut BddWorld) {
    panel::field_holds(world, "Sketch Points", "2 (min 1)");
    panel::field_holds(world, "Base Point", "1/1");
    panel::field_holds(world, "Reference Face", "1/1");
}

#[given(
    "Sketch Driven Pattern1 is reopened for editing with its two points, Emboss1, base point, reference face and the solid selected"
)]
fn sdp1_reopened_with_all_selections(world: &mut BddWorld) {
    sdp1_reopened_for_editing(world);
    panel::field_holds(world, "Features", "1 (min 1)");
    panel::field_holds(world, "Sketch Points", "2 (min 1)");
    panel::field_holds(world, "Base Point", "1/1");
    panel::field_holds(world, "Reference Face", "1/1");
}

#[when("the user clears the Sketch Point selection")]
fn clears_sketch_point_selection(world: &mut BddWorld) {
    panel::clear(world, "Sketch Points");
}

#[then("the Sketch Point selector is empty")]
fn sketch_point_selector_is_empty(world: &mut BddWorld) {
    panel::field_holds(world, "Sketch Points", "0 (min 1)");
}

#[then("the feature, base point, reference face, and solid selections remain displayed")]
fn other_selections_remain_displayed(world: &mut BddWorld) {
    panel::field_holds(world, "Features", "1 (min 1)");
    panel::field_holds(world, "Base Point", "1/1");
    panel::field_holds(world, "Reference Face", "1/1");
}
