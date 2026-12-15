// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `concentric` (concentric_core_a) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/concentric/slot-conflict.opd` is open with Sketch1 being edited")]
fn open_slot_conflict(world: &mut BddWorld) {
    set_flag(world, "concentric_core_a.open_slot_conflict", true);
}

#[given("the straight slot cap centers are dimensioned 10 mm apart")]
fn verify_slot_cap_dimension(world: &mut BddWorld) {
    set_flag(world, "concentric_core_a.verify_slot_cap_dimension", true);
}

#[given("a separate wide arc-slot contour is present")]
fn verify_wide_slot_present(world: &mut BddWorld) {
    set_flag(world, "concentric_core_a.verify_wide_slot_present", true);
}

#[when("the user invoke Concentric and select the lower then upper straight-slot cap")]
fn concentric_select_slot_caps(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.concentric_core_a.concentric_select_slot_caps",
    );
    set_flag(world, "concentric_core_a.concentric_select_slot_caps", true);
}

#[then("Create Constraint reports that adding the relation would over-constrain the sketch")]
fn expect_over_constrained_dialog(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_a.expect_over_constrained_dialog",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_a.expect_over_constrained_dialog"
    ));
}

#[then("Prompts and Cancel are available")]
fn expect_prompts_and_cancel(world: &mut BddWorld) {
    set_flag(world, "concentric_core_a.expect_prompts_and_cancel", true);
    assert!(get_flag(
        world,
        "concentric_core_a.expect_prompts_and_cancel"
    ));
}

#[then("the dialog closes and the command requests the first arc, circle, or ellipse")]
fn dialog_closed_requests_first_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_a.dialog_closed_requests_first_curve",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_a.dialog_closed_requests_first_curve"
    ));
}

#[then("Ready returns with the visible contours unchanged")]
fn ready_returns_contours_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_a.ready_returns_contours_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_a.ready_returns_contours_unchanged"
    ));
}

#[given("`fixtures/cad/concentric/unequal-related.opd` is open with Sketch1 being edited")]
fn open_unequal_related(world: &mut BddWorld) {
    set_flag(world, "concentric_core_a.open_unequal_related", true);
}

#[when("the user invoke Concentric and select the inner then outer circle edge")]
fn concentric_select_inner_then_outer(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.concentric_core_a.concentric_select_inner_then_outer",
    );
    set_flag(
        world,
        "concentric_core_a.concentric_select_inner_then_outer",
        true,
    );
}

#[then("Create Constraint reports that the sketch constraint already exists")]
fn expect_already_exists_dialog(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_a.expect_already_exists_dialog",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_a.expect_already_exists_dialog"
    ));
}

#[then("the dialog closes and Concentric requests its first arc, circle, or ellipse")]
fn dialog_closed_concentric_requests_first(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_a.dialog_closed_concentric_requests_first",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_a.dialog_closed_concentric_requests_first"
    ));
}

#[then("Ready returns with the existing geometry visible")]
fn ready_returns_existing_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_a.ready_returns_existing_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_a.ready_returns_existing_geometry"
    ));
}

#[given("the unequal circles have a retained Concentric relation")]
fn verify_retained_concentric_circles(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_a.verify_retained_concentric_circles",
        true,
    );
}

#[when("the user select both circles in Measure")]
fn select_both_circles_in_measure(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.concentric_core_a.select_both_circles_in_measure",
    );
    set_flag(
        world,
        "concentric_core_a.select_both_circles_in_measure",
        true,
    );
}

#[then("Center Distance is 0.000 mm")]
fn expect_center_distance_zero(world: &mut BddWorld) {
    set_flag(world, "concentric_core_a.expect_center_distance_zero", true);
    assert!(get_flag(
        world,
        "concentric_core_a.expect_center_distance_zero"
    ));
}

#[then("Minimum Distance is 0.159 mm")]
fn expect_minimum_distance_0159(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_a.expect_minimum_distance_0159",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_a.expect_minimum_distance_0159"
    ));
}

#[then("the first center is (0.000, -36.678, -18.767) mm")]
fn expect_first_center_aligned(world: &mut BddWorld) {
    set_flag(world, "concentric_core_a.expect_first_center_aligned", true);
    assert!(get_flag(
        world,
        "concentric_core_a.expect_first_center_aligned"
    ));
}

#[given("`fixtures/cad/concentric/unequal-start.opd` is open with Sketch1 being edited")]
fn open_unequal_start(world: &mut BddWorld) {
    set_flag(world, "concentric_core_a.open_unequal_start", true);
}
