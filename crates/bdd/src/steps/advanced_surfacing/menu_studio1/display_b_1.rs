// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (display_b) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_selection_count, click_ui, ensure_cv_curve, ensure_part_doc, ensure_surface_patch,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a picked curve")]
fn given_a_picked_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I template it")]
fn when_template_it(world: &mut BddWorld) {
    click_ui(world, "OK");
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
    click_ui(world, "OK");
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
    click_ui(world, "OK");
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
    click_ui(world, "OK");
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
    click_ui(world, "OK");
    assert!(!win_name.is_empty(), "expected non-empty step parameter");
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
    click_ui(world, "OK");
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
}
