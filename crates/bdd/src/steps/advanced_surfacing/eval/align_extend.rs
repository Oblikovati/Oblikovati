// SPDX-License-Identifier: GPL-2.0-only
//! Align and extend surface steps (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_accessible_text_contains, click_ui, ensure_cv_curve, ensure_surface_patch,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Align is active with Continuity G2 Curvature")]
fn given_align_g2_active(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I select the shared edge of P2 and then the shared edge of P1")]
fn when_select_shared_edge_p2_then_p1(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("P2's first three CV rows move so the shared edge is curvature continuous")]
fn then_p2_first_three_rows_g2(_world: &mut BddWorld) {
    expect::not_implemented(
        "P2's first three CV rows move so the shared edge is curvature continuous",
    );
}

#[then("P1 is unchanged")]
fn then_p1_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("P1 is unchanged");
}

#[given("an align preview at G1 Tangent with Lock Position Row enabled")]
fn given_align_preview_g1_lock_pos_row(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I change Continuity to G2 Curvature")]
fn when_change_continuity_to_g2(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the edge CV row of the aligned surface does not move")]
fn then_edge_cv_row_does_not_move(_world: &mut BddWorld) {
    expect::not_implemented("the edge CV row of the aligned surface does not move");
}

#[given("Align is active with Alignment Type Project and the view vector")]
fn given_align_project_view_vector(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I select a free curve end and then a surface")]
fn when_select_free_curve_end_then_surface(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("a curve-on-surface is created by projection and the curve aligns to it")]
fn then_cos_created_and_curve_aligned(_world: &mut BddWorld) {
    expect::not_implemented(
        "a curve-on-surface is created by projection and the curve aligns to it",
    );
}

#[given("an align preview at G2 between P2 and P1")]
fn given_align_preview_g2(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I set Continuity to G3 Curvature")]
fn when_set_continuity_g3(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the continuity evaluation reports matching curvature rate across the edge")]
fn then_continuity_reports_matching_g3(_world: &mut BddWorld) {
    expect::not_implemented(
        "the continuity evaluation reports matching curvature rate across the edge",
    );
}

#[given("a trimmed surface edge")]
fn given_trimmed_surface_edge(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I pick it as the edge to modify")]
fn when_pick_trimmed_edge_to_modify(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r#"^the pick is refused with the prompt "([^"]+)"$"#)]
fn then_pick_refused_with_prompt(world: &mut BddWorld, expected_prompt: String) {
    assert_accessible_text_contains(world, &expected_prompt);
}

#[given("two surfaces 2 mm apart at their shared boundary")]
fn given_two_surfaces_2mm_apart(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I align G0 with Position Influence 1.0")]
fn when_align_g0_position_influence_1(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("both boundaries move about 1 mm to meet")]
fn then_both_boundaries_move_about_1mm(_world: &mut BddWorld) {
    expect::not_implemented("both boundaries move about 1 mm to meet");
}

#[given("Extend is active with Extend Type Extrapolate and Merge off")]
fn given_extend_extrapolate_merge_off(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I select P1's free edge and drag the extension to 10 mm")]
fn when_select_p1_free_edge_drag_10mm(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a separate extension surface is created that is curvature continuous with P1")]
fn then_separate_extension_curvature_continuous(_world: &mut BddWorld) {
    expect::not_implemented(
        "a separate extension surface is created that is curvature continuous with P1",
    );
}

#[given("Extend is active with Extend Type Linear and Merge on")]
fn given_extend_linear_merge_on(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I extend P1's free edge by 10 mm")]
fn when_extend_p1_free_edge_10mm(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("P1 becomes one surface with a multi-knot at the old edge")]
fn then_p1_one_surface_with_multi_knot(_world: &mut BddWorld) {
    expect::not_implemented("P1 becomes one surface with a multi-knot at the old edge");
}

#[given("Extend By is Distance")]
fn given_extend_by_distance(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("Percentage is disabled")]
fn then_percentage_is_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Percentage"], false);
}
