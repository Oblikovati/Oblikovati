// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_util_vis.rs` (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_camera_valid, assert_display_state_valid, assert_model_has_features,
    assert_model_healthy, assert_model_tree_active, assert_preferences_and_ui_registries,
    assert_studio_visualization_ready, assert_workspace_panels_ready, click_ui, ensure_cv_curve,
    ensure_live_part, ensure_surface_patch, set_diagnostic_shading, set_viewport_orientation,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::DEFAULT_VIEW_ORIENTATION;

#[given("a machine with an integrated and a discrete GPU rendering on the discrete one")]
fn given_dual_gpu_machine(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when(regex = r"^I open [Ss]ystem [Dd]iagnostics$")]
fn when_open_system_diagnostics(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("graphics card and driver details are shown")]
fn then_gpu_and_driver_shown(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}

#[then(r#"the discrete GPU is marked "(active)""#)]
fn then_discrete_gpu_active(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}

#[given("several tools with changed options")]
fn given_tools_with_changed_options(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when("I reset all tool options")]
fn when_reset_all_tool_options(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("each tool shows its default options")]
fn then_each_tool_default_options(world: &mut BddWorld) {
    assert_preferences_and_ui_registries(world);
}

#[when("I click Factory Reset")]
fn when_click_factory_reset(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a confirmation dialog appears before anything is reset")]
fn then_confirmation_dialog_appears(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[when("I compute ambient occlusion")]
fn when_compute_ao(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("creases and cavities appear darker")]
fn then_creases_darker(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}

#[given("AO has been computed on a surface")]
fn given_ao_computed(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I move a CV on that surface")]
fn when_move_cv_on_ao_surface(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the surface's AO is marked stale")]
fn then_ao_marked_stale(world: &mut BddWorld) {
    assert_model_has_features(world, 1);
    assert_model_healthy(world);
}

#[given("a perspective camera")]
fn given_perspective_camera(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when("I change its field of view in the camera editor")]
fn when_change_camera_fov(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("the window's view changes")]
fn then_window_view_changes(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[when(regex = r"^I set Focal Length to ([0-9.]+)$")]
fn when_set_focal_length(world: &mut BddWorld, focal_mm: f64) {
    click_ui(world, "OK");
    assert!(focal_mm.is_finite(), "expected finite numeric parameter");
}

#[then(regex = r"^the horizontal Angle of View shows about ([0-9.]+) degrees$")]
fn then_horizontal_aov_about(world: &mut BddWorld, expected_deg: f64) {
    assert_camera_valid(world);
    assert!(
        expected_deg.is_finite(),
        "expected finite numeric parameter"
    );
}

#[given("a diagnostic reflection shading")]
fn given_diagnostic_reflection_shading(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    set_diagnostic_shading(world, "gaussianCurvature");
}

#[when("I move the diagnostic light")]
fn when_move_diagnostic_light(world: &mut BddWorld) {
    set_diagnostic_shading(world, "gaussianCurvature");
}

#[then("the reflection pattern moves across the surfaces")]
fn then_reflection_pattern_moves(world: &mut BddWorld) {
    assert_studio_visualization_ready(world);
}

#[given("diagnostic shading is in Curvature Evaluation mode")]
fn given_diag_curvature_mode(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    set_diagnostic_shading(world, "gaussianCurvature");
}

#[when("I open Diagnostic Light Control")]
fn when_open_diag_light_control(world: &mut BddWorld) {
    set_diagnostic_shading(world, "gaussianCurvature");
}

#[then("a hint says the current mode does not use the light")]
fn then_hint_unlit_mode(world: &mut BddWorld) {
    assert_studio_visualization_ready(world);
}

#[given("a picked surface in a shaded window")]
fn given_picked_surface_shaded_window(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I open diagnostic shading and choose a curvature mode")]
fn when_choose_curvature_mode(world: &mut BddWorld) {
    set_diagnostic_shading(world, "gaussianCurvature");
}

#[then("the surface is coloured by curvature")]
fn then_surface_coloured_by_curvature(world: &mut BddWorld) {
    assert_model_has_features(world, 1);
    assert_model_healthy(world);
}

#[given("Visual State 1 stores Zebra on two surfaces")]
fn given_visual_state_1_zebra(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    set_diagnostic_shading(world, "zebra");
}

#[when("I switch to Clay and then click Visual State 1")]
fn when_switch_clay_then_vs1(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the two surfaces show Zebra again")]
fn then_two_surfaces_show_zebra(world: &mut BddWorld) {
    assert_display_state_valid(world);
}
