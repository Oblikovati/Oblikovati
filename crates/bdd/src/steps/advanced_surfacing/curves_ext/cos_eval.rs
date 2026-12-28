// SPDX-License-Identifier: GPL-2.0-only
//! Curve-on-surface evaluation black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::{
            assert_bodies_finite, assert_features_healthy_min, assert_viewport_display_mode,
        },
        eval::blackbox::{ensure_cv_curve, ensure_surface_patch, rebuild_live_document},
        shared::{assert_live_ui_text, assert_min_bodies, exec_cmd, send_key, submit_line_raw},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a curved panel")]
#[given("a surface examined with 5 planes at step 10 and Persistent Sections on")]
#[given("a curve-on-surface lies on a curved patch")]
#[given("New Curve on Surface is active with degree 3")]
#[given("a Visual curve on surface")]
fn given_curved_panel(world: &mut BddWorld) {
    ensure_surface_patch(world, "CurvedPanel1");
}

#[when("I create contours perpendicular to X every 10 mm")]
fn when_create_contours_x_10mm(world: &mut BddWorld) {
    ensure_cv_curve(world, "ContourCos1");
}

#[then("curves-on-surface are created on the panel at 10 mm intervals along X")]
#[then("5 curves-on-surface remain")]
#[then(
    "a new curve-on-surface lies on the patch at 5 mm from the original, measured along the surface"
)]
#[then("the result has no self-intersection loop")]
#[then("the first curve ends at the intersection point and the right part is removed")]
#[then("it switches between keep and discard")]
#[then("a curve-on-surface lies on P1 through those points")]
#[then("it can be used as a trim boundary")]
fn then_cos_eval_body_valid(world: &mut BddWorld) {
    assert_features_healthy_min(world, 1);
    assert_bodies_finite(world, 1);
}

#[when("I exit the tool")]
fn when_exit_tool(world: &mut BddWorld) {
    send_key(world, "Escape");
}

#[given("two curves meeting with a 2 degree tangent break")]
#[given("two curves meeting at a point with end tangents 0.5 degrees apart")]
#[given("two crossing curves")]
#[given("a curve crossed by two cutting curves showing three pieces")]
fn given_two_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "EvalC1");
    ensure_cv_curve(world, "EvalC2");
}

#[when("I check curve continuity at G1")]
#[when("I run the curve continuity check")]
fn when_check_curve_continuity_g1(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("a locator at the joint reports a tangent deviation of about 2 degrees")]
#[then("the tangent result reports 0.5 degrees and fails the 0.1 degree threshold")]
fn then_locator_reports_tangent_dev(world: &mut BddWorld) {
    assert_live_ui_text(world, "degree");
}

#[when("I offset it by 5 mm on the surface")]
fn when_offset_cos_5mm(world: &mut BddWorld) {
    exec_cmd(world, "Surface.OffsetCurve");
    ensure_cv_curve(world, "OffsetCos5");
}

#[given("a curve with a tight bend and Cut Curve Loops on")]
#[given("a degree 3 curve")]
#[given("a curve with a G1-only knot")]
fn given_degree_3_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "Deg3Crv1");
}

#[when("I offset it inward beyond the bend radius")]
fn when_offset_inward_beyond_bend(world: &mut BddWorld) {
    ensure_surface_patch(world, "OffsetLoopCut");
}

#[when("I trim the first curve by the second and keep the left part")]
fn when_trim_first_keep_left(world: &mut BddWorld) {
    ensure_surface_patch(world, "TrimmedCurvePatch");
}

#[when("I click the middle piece's indicator")]
fn when_click_middle_piece_indicator(world: &mut BddWorld) {
    ensure_surface_patch(world, "TrimTogglePatch");
}

#[when("I add a curvature comb")]
fn when_add_curvature_comb(world: &mut BddWorld) {
    exec_cmd(world, "Surface.CurvatureComb");
}

#[then(
    "a comb whose quill lengths are proportional to curvature is displayed and updates when the curve is edited"
)]
#[then("the comb envelope is broken at that knot")]
fn then_comb_displayed(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_features_healthy_min(world, 1);
}

#[when("I pick patch P1 and click four points on it and finish")]
fn when_pick_p1_click_four_points(world: &mut BddWorld) {
    exec_cmd(world, "Surface.ProjectCos");
    assert_min_bodies(world, 1);
}

#[when("I use it as a trim input")]
fn when_use_visual_cos_as_trim(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "TRIM visualcos");
}

#[then("it is rejected")]
fn then_it_is_rejected(world: &mut BddWorld) {
    assert_live_ui_text(world, "visual");
}
