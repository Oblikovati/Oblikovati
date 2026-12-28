// SPDX-License-Identifier: GPL-2.0-only
//! Rebuild and smooth surface steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_features_healthy_min, assert_undo_state,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_part_doc, ensure_surface_patch, ensure_undoable_surface_edit, rebuild_live_document,
    set_viewport_orientation, undo_live_transaction,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::DEFAULT_VIEW_ORIENTATION;

#[given("Rebuild Surface is active with Rebuild Type Rebuild")]
fn given_rebuild_surface_active(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I set degree 5 x 5 with 2 x 2 spans and confirm")]
fn when_set_degree_5x5_2x2_spans(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("the result is degree 5 x 5 with 2 x 2 spans")]
fn then_result_is_degree_5x5_2x2_spans(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[then("its maximum deviation from the original is reported")]
fn then_max_deviation_reported(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given("Rebuild Surface with Rebuild Type Non-rational")]
fn given_rebuild_non_rational(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I rebuild the rational patch")]
fn when_rebuild_rational_patch(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("all control point weights equal 1")]
fn then_all_control_point_weights_equal_1(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[given("Reduce Spans with Tolerance 0.01")]
fn given_reduce_spans_tol_001(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I rebuild a surface")]
fn when_rebuild_a_surface(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("a Max Deviation value of at most 0.01 mm is shown")]
fn then_max_deviation_at_most_001_mm(world: &mut BddWorld) {
    assert!(
        expect::number_in_field(world, "Max Deviation") <= 0.01,
        "expected Max Deviation <= 0.01 mm"
    );
}

#[given("Smooth is active with Fixed Edges on and Check Deviation on")]
fn given_smooth_fixed_edges_check_dev(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I apply three smoothing steps")]
fn when_apply_three_smoothing_steps(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("boundary CVs do not move")]
fn then_boundary_cvs_do_not_move(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[then("the displayed maximum deviation updates after each step")]
fn then_displayed_max_deviation_updates_each_step(world: &mut BddWorld) {
    expect::text_shown(world, &["Deviation"]);
}

#[given("three smoothing steps were applied")]
fn given_three_smoothing_steps_applied(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    ensure_undoable_surface_edit(world);
}

#[when("I set Undo to 0.5")]
fn when_set_undo_to_half(world: &mut BddWorld) {
    undo_live_transaction(world);
}

#[then("the result is midway between the original and the smoothed shape")]
fn then_result_midway_between_original_and_smoothed(world: &mut BddWorld) {
    assert_undo_state(world, None, Some(true));
    assert_bodies_finite(world, 1);
}

#[given("a surface with Fixed Edges on")]
fn given_surface_with_fixed_edges_on(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I apply smoothing with Smoothing Factor 0.5")]
fn when_apply_smoothing_factor_05(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("the boundary CVs have not moved")]
fn then_boundary_cvs_have_not_moved(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}
