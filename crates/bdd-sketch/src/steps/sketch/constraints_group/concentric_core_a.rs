// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `concentric` (concentric_core_a) Cucumber steps (#4306).

use super::concentric_tool::{self, CONCENTRIC};
use super::{common, relation_flow, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::ops::fetch_active_dimensions;
use crate::steps::sketch::{measure_tool, relation_checks, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The centers of the ends of the straight slot, in centimeters.
const CAPS_APART: f64 = 1.0;
/// Each slot has two ends.
const SLOT_ENDS: usize = 4;

#[given("`fixtures/cad/concentric/slot-conflict.opd` is open with Sketch1 being edited")]
fn open_slot_conflict(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/concentric/slot-conflict.opd");
}

#[given("the straight slot cap centers are dimensioned 10 mm apart")]
fn verify_slot_cap_dimension(world: &mut BddWorld) {
    let sizes = fetch_active_dimensions(world);
    let holds = sizes.iter().any(|size| size.expression == "10 mm");
    assert!(holds, "dimensions: expected one of 10 mm, got {sizes:?}");
    concentric_tool::slot_caps(world, CAPS_APART);
}

#[given("a separate wide arc-slot contour is present")]
fn verify_wide_slot_present(world: &mut BddWorld) {
    let arcs = concentric_tool::rounds(world);
    assert_eq!(arcs.len(), SLOT_ENDS, "arcs of two slots: {arcs:?}");
}

#[when("the user invoke Concentric and select the lower then upper straight-slot cap")]
fn concentric_select_slot_caps(world: &mut BddWorld) {
    let caps = concentric_tool::slot_caps(world, CAPS_APART);
    relation_tool::select(world, CONCENTRIC, &caps);
}

#[then("Create Constraint reports that adding the relation would over-constrain the sketch")]
fn expect_over_constrained_dialog(world: &mut BddWorld) {
    let reason = "Adding this constraint will over-constrain the sketch";
    expect::text_shown(world, &["Create Constraint", reason]);
    relation_flow::has(world, CONCENTRIC, 0);
}

#[then("Prompts and Cancel are available")]
fn expect_prompts_and_cancel(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Prompts >>", "Cancel"], true);
}

#[then("the dialog closes and the command requests the first arc, circle, or ellipse")]
fn dialog_closed_requests_first_curve(world: &mut BddWorld) {
    expect::text_absent(world, &["Create Constraint"]);
    relation_tool::asks_first(world);
}

#[then("Ready returns with the visible contours unchanged")]
fn ready_returns_contours_unchanged(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, CONCENTRIC, 0);
}

#[given("`fixtures/cad/concentric/unequal-related.opd` is open with Sketch1 being edited")]
fn open_unequal_related(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/concentric/unequal-related.opd");
}

#[when("the user invoke Concentric and select the inner then outer circle edge")]
fn concentric_select_inner_then_outer(world: &mut BddWorld) {
    // The first circle of the sketch is the smaller one.
    let circles = common::circle_pair(world);
    relation_tool::select(world, CONCENTRIC, &circles);
}

#[then("Create Constraint reports that the sketch constraint already exists")]
fn expect_already_exists_dialog(world: &mut BddWorld) {
    let reason = "Sketch constraint already exists";
    expect::text_shown(world, &["Create Constraint", reason]);
    // The scenarios of Collinear use these words too; each sketch has one relation.
    relation_flow::has_only_one_of(world, &[CONCENTRIC, "Collinear"]);
}

#[then("the dialog closes and Concentric requests its first arc, circle, or ellipse")]
fn dialog_closed_concentric_requests_first(world: &mut BddWorld) {
    dialog_closed_requests_first_curve(world);
}

#[then("Ready returns with the existing geometry visible")]
fn ready_returns_existing_geometry(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, CONCENTRIC, 1);
}

#[given("the unequal circles have a retained Concentric relation")]
fn verify_retained_concentric_circles(world: &mut BddWorld) {
    relation_flow::has(world, CONCENTRIC, 1);
    relation_checks::diameters_are(world, [4.095, 4.413]);
    trace::note_start(world);
}

#[when("the user select both circles in Measure")]
fn select_both_circles_in_measure(world: &mut BddWorld) {
    let circles = common::circle_pair(world);
    measure_tool::select(world, &circles);
}

#[then("Center Distance is 0.000 mm")]
fn expect_center_distance_zero(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Distance 0.000 mm"]);
}

#[then("Minimum Distance is 0.159 mm")]
fn expect_minimum_distance_0159(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 0.159 mm"]);
}

#[then("the first center is (0.000, -36.678, -18.767) mm")]
fn expect_first_center_aligned(world: &mut BddWorld) {
    measure_tool::first_center_is(world, "(0.000, -36.678, -18.767) mm");
}

#[given("`fixtures/cad/concentric/unequal-start.opd` is open with Sketch1 being edited")]
fn open_unequal_start(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/concentric/unequal-start.opd");
}
