// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_util_vis.rs` (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_cv_curve, ensure_part_doc, ensure_surface_patch, set_diagnostic_shading,
    set_viewport_orientation,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::DEFAULT_VIEW_ORIENTATION;

#[given("a machine with an integrated and a discrete GPU rendering on the discrete one")]
fn given_dual_gpu_machine(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r"^I open [Ss]ystem [Dd]iagnostics$")]
fn when_open_system_diagnostics(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("graphics card and driver details are shown")]
fn then_gpu_and_driver_shown(_world: &mut BddWorld) {
    expect::not_implemented("graphics card and driver details are shown");
}

#[then(r#"the discrete GPU is marked "(active)""#)]
fn then_discrete_gpu_active(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("several tools with changed options")]
fn given_tools_with_changed_options(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I reset all tool options")]
fn when_reset_all_tool_options(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("each tool shows its default options")]
fn then_each_tool_default_options(_world: &mut BddWorld) {
    expect::not_implemented("each tool shows its default options");
}

#[when("I click Factory Reset")]
fn when_click_factory_reset(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a confirmation dialog appears before anything is reset")]
fn then_confirmation_dialog_appears(_world: &mut BddWorld) {
    expect::not_implemented("a confirmation dialog appears before anything is reset");
}

#[when("I compute ambient occlusion")]
fn when_compute_ao(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("creases and cavities appear darker")]
fn then_creases_darker(_world: &mut BddWorld) {
    expect::not_implemented("creases and cavities appear darker");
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
fn then_ao_marked_stale(_world: &mut BddWorld) {
    expect::not_implemented("the surface's AO is marked stale");
}

#[given("a perspective camera")]
fn given_perspective_camera(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I change its field of view in the camera editor")]
fn when_change_camera_fov(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("the window's view changes")]
fn then_window_view_changes(_world: &mut BddWorld) {
    expect::not_implemented("the window's view changes");
}

#[when(regex = r"^I set Focal Length to ([0-9.]+)$")]
fn when_set_focal_length(world: &mut BddWorld, focal_mm: f64) {
    click_ui(world, "OK");
    assert!(focal_mm.is_finite(), "expected finite numeric parameter");
}

#[then(regex = r"^the horizontal Angle of View shows about ([0-9.]+) degrees$")]
fn then_horizontal_aov_about(
    _world: &mut BddWorld,
    _expected_deg: f64,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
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
fn then_reflection_pattern_moves(_world: &mut BddWorld) {
    expect::not_implemented("the reflection pattern moves across the surfaces");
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
fn then_hint_unlit_mode(_world: &mut BddWorld) {
    expect::not_implemented("a hint says the current mode does not use the light");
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
fn then_surface_coloured_by_curvature(_world: &mut BddWorld) {
    expect::not_implemented("the surface is coloured by curvature");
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
fn then_two_surfaces_show_zebra(_world: &mut BddWorld) {
    expect::not_implemented("the two surfaces show Zebra again");
}
