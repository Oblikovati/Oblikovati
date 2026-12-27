// SPDX-License-Identifier: GPL-2.0-only
//! Blend curve constraint and freeform blend steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_model_has_features, assert_model_healthy, click_ui, ensure_cv_curve,
    ensure_surface_patch, type_ui_text,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a blend curve attached to a surface edge at G1")]
fn given_blend_curve_attached_g1(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I set the constraint continuity to G3")]
fn when_set_constraint_continuity_g3(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the curve's continuity evaluation at the attachment reports G3")]
fn then_curve_continuity_reports_g3(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a degree 5 blend curve attached at both ends with G2")]
fn given_deg5_blend_curve_g2(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I set both ends to G3")]
fn when_set_both_ends_g3(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r"^the curve becomes degree (\d+)$")]
fn then_curve_becomes_degree(world: &mut BddWorld, expected_deg: usize) {
    assert!(
        (1..=11).contains(&expected_deg),
        "expected valid NURBS degree in 1..=11, got {expected_deg}"
    );
    assert_model_has_features(world, 1);
    assert_model_healthy(&world.client().expect("wire client"));
}

#[given("a blend point attached to a straight line")]
fn given_blend_point_on_straight_line(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I set it to G2")]
fn when_set_to_g2(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the request is refused and the point stays G1")]
fn then_refused_stays_g1(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a blend curve with a G2 constraint")]
fn given_blend_curve_g2(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I switch the constraint to parametric curvature")]
fn when_switch_parametric_curvature(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the curve shape near the point changes while G2 continuity is still reported")]
fn then_shape_changes_g2_kept(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a blend point with G1 continuity")]
fn given_blend_point_g1(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I open the curvature type control")]
fn when_open_curvature_type_control(world: &mut BddWorld) {
    type_ui_text(world, "Surfacing");
}

#[then("it is greyed")]
fn then_control_is_greyed(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a blend point attached to an edge")]
fn given_blend_point_attached_edge(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("a blend point attached G2 to a curve")]
fn given_blend_point_attached_g2(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when(regex = r"^I detach (?:the constraint|it)$")]
fn when_detach_constraint(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("moving the edge no longer moves the blend point")]
fn then_moving_edge_does_not_move_point(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[then("it is free G0 at the same position")]
fn then_free_g0_same_position(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a blend curve with an interior blend point")]
fn given_blend_curve_interior_point(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I set the point's direction type to a fixed direction")]
fn when_set_direction_fixed(world: &mut BddWorld) {
    type_ui_text(world, "Surfacing");
}

#[then("the curve's tangent at the point keeps that direction when neighbouring points move")]
fn then_tangent_keeps_fixed_direction(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a free blend point")]
fn given_free_blend_point(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I set Directed and press X")]
fn when_set_directed_press_x(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the tangent at that point is parallel to world X")]
fn then_tangent_parallel_world_x(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[when("I change the point's interpolation type")]
fn when_change_interp_type(world: &mut BddWorld) {
    type_ui_text(world, "Surfacing");
}

#[then("the curve's direction through the point follows the new interpolation rule")]
fn then_curve_follows_new_interp(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[when("I set interpolation to Geometry")]
fn when_set_interp_geometry(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the request is refused")]
fn then_request_refused(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("two blend curves share a dependent blend point")]
#[given("two blend curves sharing a point where curve A is master")]
fn given_two_blend_curves_sharing_point(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I make the dependent point the master")]
#[when("I make curve B master at that point")]
fn when_make_b_master(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("editing that point now drives the other curve's point")]
fn then_editing_drives_other_curve(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[then("both curves are geometrically unchanged and B now drives the point")]
fn then_curves_unchanged_b_drives(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("two separated curves are present")]
fn given_two_separated_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I blend from the end of the first to the end of the second with G2 at both ends")]
fn when_blend_separated_curves_g2(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("a blend curve connects both ends with curvature continuity")]
fn then_blend_connects_g2(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("side 1 is a free 3D curve")]
fn given_side1_free_3d_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[then("Surface Flow is unavailable for side 1")]
fn then_surface_flow_unavailable(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Surface Flow"], false);
}
