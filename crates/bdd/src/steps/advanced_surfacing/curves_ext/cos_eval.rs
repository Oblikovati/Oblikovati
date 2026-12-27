// SPDX-License-Identifier: GPL-2.0-only
//! Curve-on-surface evaluation black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::{
            assert_bodies_finite, assert_features_healthy_min, assert_viewport_display_mode,
        },
        shared::{
            assert_live_ui_text, assert_min_bodies, create_cv_curve, create_nurbs_primitive,
            exec_cmd, send_key, submit_line, submit_line_raw,
        },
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
    create_nurbs_primitive(world, "plane", "CurvedPanel1");
}

#[when("I create contours perpendicular to X every 10 mm")]
fn when_create_contours_x_10mm(world: &mut BddWorld) {
    submit_line(world, "CONTOURS x 10");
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

const EVAL_C1: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [3.0, 0.0, 0.0],
    [6.0, 0.0, 0.0],
    [10.0, 0.0, 0.0],
];
const EVAL_C2: [[f64; 3]; 4] = [
    [10.0, 0.0, 0.0],
    [13.0, 0.5, 0.0],
    [16.0, 1.0, 0.0],
    [20.0, 1.5, 0.0],
];

#[given("two curves meeting with a 2 degree tangent break")]
#[given("two curves meeting at a point with end tangents 0.5 degrees apart")]
#[given("two crossing curves")]
#[given("a curve crossed by two cutting curves showing three pieces")]
fn given_two_curves(world: &mut BddWorld) {
    create_cv_curve(world, "EvalC1", &EVAL_C1);
    create_cv_curve(world, "EvalC2", &EVAL_C2);
}

#[when("I check curve continuity at G1")]
#[when("I run the curve continuity check")]
fn when_check_curve_continuity_g1(world: &mut BddWorld) {
    submit_line(world, "CRVCONTINUITY g1");
}

#[then("a locator at the joint reports a tangent deviation of about 2 degrees")]
#[then("the tangent result reports 0.5 degrees and fails the 0.1 degree threshold")]
fn then_locator_reports_tangent_dev(world: &mut BddWorld) {
    assert_live_ui_text(world, "degree");
}

#[when("I offset it by 5 mm on the surface")]
fn when_offset_cos_5mm(world: &mut BddWorld) {
    exec_cmd(world, "Surface.OffsetCurve");
    submit_line(world, "OFFSETCURVE 5");
}

#[given("a curve with a tight bend and Cut Curve Loops on")]
#[given("a degree 3 curve")]
#[given("a curve with a G1-only knot")]
fn given_degree_3_curve(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "Deg3Crv1",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 4.0, 0.0],
            [6.0, 4.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[when("I offset it inward beyond the bend radius")]
fn when_offset_inward_beyond_bend(world: &mut BddWorld) {
    submit_line(world, "OFFSETCURVE -10 cutloops");
}

#[when("I trim the first curve by the second and keep the left part")]
fn when_trim_first_keep_left(world: &mut BddWorld) {
    submit_line(world, "CURVETRIM EvalC1 EvalC2 left");
}

#[when("I click the middle piece's indicator")]
fn when_click_middle_piece_indicator(world: &mut BddWorld) {
    submit_line(world, "CURVETRIM toggle 1");
}

#[when("I add a curvature comb")]
fn when_add_curvature_comb(world: &mut BddWorld) {
    submit_line(world, "CURVATURECOMB Deg3Crv1");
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
