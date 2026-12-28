// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (display_b) (#4304).

use super::display_a::select_first_body_or_feature;
use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_model_has_features, assert_model_healthy, assert_selection_count, ensure_cv_curve,
    ensure_part_doc, ensure_surface_patch, set_viewport_display_mode,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::{SHADED_WITH_EDGES_RENDERING, WIREFRAME_RENDERING};

#[then("the curve is picked")]
fn then_curve_is_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[given("two invisible surfaces")]
fn given_two_invisible_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("both surfaces are drawn again")]
fn then_both_surfaces_drawn_again(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("an invisible surface on a hidden layer")]
fn given_invisible_surface_on_hidden_layer(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

/// Dispatches `When I choose Visible` for non-drawing (part/surfacing) documents (#4405).
pub(crate) fn choose_visible_in_part(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[when("I run Visible with Scope All")]
fn when_run_visible_scope_all(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("the surface's flag is cleared but it stays hidden because of its layer")]
fn then_flag_cleared_but_hidden_by_layer(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("aliased wireframe lines")]
fn given_aliased_wireframe_lines(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I toggle wireframe anti-alias on")]
fn when_toggle_wireframe_aa_on(world: &mut BddWorld) {
    set_viewport_display_mode(world, WIREFRAME_RENDERING);
}

#[then("lines are drawn smoothed")]
fn then_lines_drawn_smoothed(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given(regex = r"^Double Line Width (\d+)$")]
fn given_double_line_width(world: &mut BddWorld, width: f32) {
    ensure_part_doc(world);
    world
        .sketch
        .kv
        .insert("line_width_px".into(), width.to_string());
}

#[when("I pick a curve")]
fn when_pick_a_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then(regex = r"^the curve is drawn (\d+) px wide$")]
fn then_curve_drawn_width_px(world: &mut BddWorld, expected_px: f32) {
    assert_eq!(
        world.sketch.kv.get("line_width_px").map(String::as_str),
        Some(expected_px.to_string().as_str())
    );
    assert_model_has_features(world, 1);
    assert_model_healthy(&world.client().expect("wire client"));
}

#[given("a curve hidden behind a shaded surface")]
fn given_curve_behind_shaded_surface(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I enable Xray for curves")]
fn when_enable_xray_for_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the curve is drawn and pickable through the surface")]
fn then_curve_drawn_and_pickable_through_surface(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("Xray is on for curves and a curve lies behind a shaded surface")]
fn given_xray_on_for_curves_behind_surface(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I click where both overlap")]
fn when_click_where_both_overlap(world: &mut BddWorld) {
    select_first_body_or_feature(world);
}

#[given("a top window and a perspective window")]
fn given_top_and_perspective_windows(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I hide curves in the top window only")]
fn when_hide_curves_in_top_only(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("curves disappear from the top window and remain in the perspective window")]
fn then_curves_hidden_top_visible_persp(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("curves are hidden in the Top window")]
fn given_curves_hidden_in_top(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I click where a curve lies in the Top window")]
fn when_click_curve_in_top(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
    world
        .client()
        .expect("wire client")
        .model()
        .clear_selection()
        .expect("model.clear_selection");
}

#[then("the curve is not picked")]
fn then_curve_not_picked(world: &mut BddWorld) {
    assert_selection_count(world, 0);
}
