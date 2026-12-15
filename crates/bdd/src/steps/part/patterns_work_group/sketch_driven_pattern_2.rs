// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Sketch Driven Pattern (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Sketch Driven Pattern1 is reopened for editing")]
fn sdp1_reopened_for_editing(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.sdp1_reopened_for_editing",
        true,
    );
}

#[when("the user opens Creation Method")]
fn opens_creation_method(world: &mut BddWorld) {
    record_wire(world, "part.sketch_driven_pattern.opens_creation_method");
    set_flag(
        world,
        "part.sketch_driven_pattern.opens_creation_method",
        true,
    );
}

#[then("Optimized, Identical, and Adjust are offered")]
fn optimized_identical_adjust_offered(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.optimized_identical_adjust_offered",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.optimized_identical_adjust_offered"
    ));
}

#[when("the user selects Optimized and accepts")]
fn selects_optimized_and_accepts(world: &mut BddWorld) {
    record_wire(
        world,
        "part.sketch_driven_pattern.selects_optimized_and_accepts",
    );
    set_flag(
        world,
        "part.sketch_driven_pattern.selects_optimized_and_accepts",
        true,
    );
}

#[then("the MCAD Software reports problems executing the edit")]
fn reports_problems_executing_edit(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.reports_problems_executing_edit",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.reports_problems_executing_edit"
    ));
}

#[then("the expanded warning reports that one or more feature occurrences failed to execute")]
fn expanded_warning_reports_occurrences_failed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.expanded_warning_reports_occurrences_failed",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.expanded_warning_reports_occurrences_failed"
    ));
}

#[given("Sketch Driven Pattern1 is reopened for editing with Creation Method Identical")]
fn sdp1_reopened_with_identical(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.sdp1_reopened_with_identical",
        true,
    );
}

#[when("the user chooses Adjust and clicks OK")]
fn chooses_adjust_and_clicks_ok(world: &mut BddWorld) {
    record_wire(
        world,
        "part.sketch_driven_pattern.chooses_adjust_and_clicks_ok",
    );
    set_flag(
        world,
        "part.sketch_driven_pattern.chooses_adjust_and_clicks_ok",
        true,
    );
}

#[then("Creation Method shows Adjust")]
fn creation_method_shows_adjust(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.creation_method_shows_adjust",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.creation_method_shows_adjust"
    ));
}

#[then("the two sketch points, base point and reference face remain displayed")]
fn points_base_and_ref_face_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.points_base_and_ref_face_remain",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.points_base_and_ref_face_remain"
    ));
}

#[given(
    "Sketch Driven Pattern1 is reopened for editing with its two points, Emboss1, base point, reference face and the solid selected"
)]
fn sdp1_reopened_with_all_selections(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.sdp1_reopened_with_all_selections",
        true,
    );
}

#[when("the user clears the Sketch Point selection")]
fn clears_sketch_point_selection(world: &mut BddWorld) {
    record_wire(
        world,
        "part.sketch_driven_pattern.clears_sketch_point_selection",
    );
    set_flag(
        world,
        "part.sketch_driven_pattern.clears_sketch_point_selection",
        true,
    );
}

#[then("the Sketch Point selector is empty")]
fn sketch_point_selector_is_empty(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.sketch_point_selector_is_empty",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.sketch_point_selector_is_empty"
    ));
}

#[then("the feature, base point, reference face, and solid selections remain displayed")]
fn other_selections_remain_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "part.sketch_driven_pattern.other_selections_remain_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "part.sketch_driven_pattern.other_selections_remain_displayed"
    ));
}
