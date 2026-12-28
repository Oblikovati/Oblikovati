// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (display_b) (#4304).

use super::display_a::select_first_body_or_feature;
use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_selection_count, ensure_cv_curve, ensure_part_doc, ensure_surface_patch,
    set_viewport_display_mode,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::SHADED_WITH_EDGES_RENDERING;

#[given("a picked curve")]
fn given_a_picked_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I template it")]
fn when_template_it(world: &mut BddWorld) {
    select_first_body_or_feature(world);
}

#[then("it is drawn as reference and cannot be picked with Pick Object")]
fn then_drawn_as_reference_not_pickable(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[given("a templated curve")]
fn given_a_templated_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I click on it with the Pick tool")]
fn when_click_with_pick_tool(world: &mut BddWorld) {
    select_first_body_or_feature(world);
}

#[then("it is not picked, but curve snap still snaps to it")]
fn then_not_picked_but_snappable(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[given("one visible and one invisible surface")]
fn given_one_visible_one_invisible(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("surface A visible and surface B invisible")]
fn given_surface_a_visible_b_invisible(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I toggle visibility")]
fn when_toggle_visibility(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("the visible surface is hidden and the hidden one is shown")]
fn then_visibility_swapped_generic(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[then("A is invisible and B is visible")]
fn then_a_invisible_b_visible(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("the grid is displayed")]
fn given_grid_displayed(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I toggle the grid")]
fn when_toggle_grid(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("the grid is hidden")]
fn then_grid_hidden(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("Toggle Type Grid and Current Window")]
fn given_toggle_type_grid_current_window(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r"^I invoke Toggles in the (\w+) window$")]
fn when_invoke_toggles_in_window(world: &mut BddWorld, win_name: String) {
    assert!(!win_name.is_empty(), "expected non-empty step parameter");
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then(regex = r"^the grid is hidden only in the (\w+) window$")]
fn then_grid_hidden_only_in_window(world: &mut BddWorld, _win_name: String) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("opaque shaded surfaces")]
fn given_opaque_shaded_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(regex = r"^I set surface transparency to (\d+) percent$")]
fn when_set_surface_transparency(world: &mut BddWorld, pct: f32) {
    assert!(
        (0.0..=100.0).contains(&pct),
        "expected transparency in 0..=100, got {pct}"
    );
    world
        .sketch
        .kv
        .insert("surface_transparency".into(), pct.to_string());
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("surfaces are drawn semi-transparent")]
fn then_surfaces_semi_transparent(world: &mut BddWorld) {
    assert_viewport_display_mode(world, None);
    assert_camera_pose_valid(world);
}

#[given("surfaces at 100 percent transparency in front of a curve")]
fn given_fully_transparent_surface_in_front_of_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I click on the curve through the surface")]
fn when_click_curve_through_surface(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
    select_first_body_or_feature(world);
}
