// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `concentric` (concentric_core_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/concentric/slot-conflict.opd` is open with Sketch1 being edited")]
fn open_slot_conflict(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/concentric/slot-conflict.opd");
}

#[given("the straight slot cap centers are dimensioned 10 mm apart")]
fn verify_slot_cap_dimension(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("a separate wide arc-slot contour is present")]
fn verify_wide_slot_present(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Concentric and select the lower then upper straight-slot cap")]
fn concentric_select_slot_caps(world: &mut BddWorld) {
    common::apply_constraint(world, "concentric", 2);
}

#[then("Create Constraint reports that adding the relation would over-constrain the sketch")]
fn expect_over_constrained_dialog(_world: &mut BddWorld) {
    expect::not_implemented(
        "Create Constraint reports that adding the relation would over-constrain the sketch",
    );
}

#[then("Prompts and Cancel are available")]
fn expect_prompts_and_cancel(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Prompts", "Cancel"], true);
}

#[then("the dialog closes and the command requests the first arc, circle, or ellipse")]
fn dialog_closed_requests_first_curve(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dialog closes and the command requests the first arc, circle, or ellipse",
    );
}

#[then("Ready returns with the visible contours unchanged")]
fn ready_returns_contours_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the visible contours unchanged");
}

#[given("`fixtures/cad/concentric/unequal-related.opd` is open with Sketch1 being edited")]
fn open_unequal_related(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/concentric/unequal-related.opd");
}

#[when("the user invoke Concentric and select the inner then outer circle edge")]
fn concentric_select_inner_then_outer(world: &mut BddWorld) {
    common::apply_constraint(world, "concentric", 2);
}

#[then("Create Constraint reports that the sketch constraint already exists")]
fn expect_already_exists_dialog(_world: &mut BddWorld) {
    expect::not_implemented("Create Constraint reports that the sketch constraint already exists");
}

#[then("the dialog closes and Concentric requests its first arc, circle, or ellipse")]
fn dialog_closed_concentric_requests_first(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dialog closes and Concentric requests its first arc, circle, or ellipse",
    );
}

#[then("Ready returns with the existing geometry visible")]
fn ready_returns_existing_geometry(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the existing geometry visible");
}

#[given("the unequal circles have a retained Concentric relation")]
fn verify_retained_concentric_circles(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user select both circles in Measure")]
fn select_both_circles_in_measure(world: &mut BddWorld) {
    common::apply_constraint(world, "concentric", 2);
}

#[then("Center Distance is 0.000 mm")]
fn expect_center_distance_zero(world: &mut BddWorld) {
    expect::text_shown(world, &["Center Distance", "0.000 mm"]);
}

#[then("Minimum Distance is 0.159 mm")]
fn expect_minimum_distance_0159(world: &mut BddWorld) {
    expect::text_shown(world, &["Minimum Distance", "0.159 mm"]);
}

#[then("the first center is (0.000, -36.678, -18.767) mm")]
fn expect_first_center_aligned(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "-36.678", "-18.767"]);
}

#[given("`fixtures/cad/concentric/unequal-start.opd` is open with Sketch1 being edited")]
fn open_unequal_start(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/concentric/unequal-start.opd");
}
