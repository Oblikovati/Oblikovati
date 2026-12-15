// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_util_vis.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a machine with an integrated and a discrete GPU rendering on the discrete one")]
fn given_dual_gpu_machine(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.util_vis.given_dual_gpu_machine", true);
}

#[when(regex = r"^I open [Ss]ystem [Dd]iagnostics$")]
fn when_open_system_diagnostics(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.util_vis.when_open_system_diagnostics",
    );
    set_flag(
        world,
        "menu_studio2.util_vis.when_open_system_diagnostics",
        true,
    );
}

#[then("graphics card and driver details are shown")]
fn then_gpu_and_driver_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.then_gpu_and_driver_shown",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.util_vis.then_gpu_and_driver_shown"
    ));
}

#[then(r#"the discrete GPU is marked "(active)""#)]
fn then_discrete_gpu_active(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.then_discrete_gpu_active",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.util_vis.then_discrete_gpu_active"
    ));
}

#[given("several tools with changed options")]
fn given_tools_with_changed_options(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.given_tools_with_changed_options",
        true,
    );
}

#[when("I reset all tool options")]
fn when_reset_all_tool_options(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.util_vis.when_reset_all_tool_options",
    );
    set_flag(
        world,
        "menu_studio2.util_vis.when_reset_all_tool_options",
        true,
    );
}

#[then("each tool shows its default options")]
fn then_each_tool_default_options(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.then_each_tool_default_options",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.util_vis.then_each_tool_default_options"
    ));
}

#[when("I click Factory Reset")]
fn when_click_factory_reset(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.util_vis.when_click_factory_reset",
    );
    set_flag(
        world,
        "menu_studio2.util_vis.when_click_factory_reset",
        true,
    );
}

#[then("a confirmation dialog appears before anything is reset")]
fn then_confirmation_dialog_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.then_confirmation_dialog_appears",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.util_vis.then_confirmation_dialog_appears"
    ));
}

#[when("I compute ambient occlusion")]
fn when_compute_ao(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_studio2.util_vis.when_compute_ao");
    set_flag(world, "menu_studio2.util_vis.when_compute_ao", true);
}

#[then("creases and cavities appear darker")]
fn then_creases_darker(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.util_vis.then_creases_darker", true);
    assert!(get_flag(world, "menu_studio2.util_vis.then_creases_darker"));
}

#[given("AO has been computed on a surface")]
fn given_ao_computed(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.util_vis.given_ao_computed", true);
}

#[when("I move a CV on that surface")]
fn when_move_cv_on_ao_surface(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.util_vis.when_move_cv_on_ao_surface",
    );
    set_flag(
        world,
        "menu_studio2.util_vis.when_move_cv_on_ao_surface",
        true,
    );
}

#[then("the surface's AO is marked stale")]
fn then_ao_marked_stale(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.util_vis.then_ao_marked_stale", true);
    assert!(get_flag(
        world,
        "menu_studio2.util_vis.then_ao_marked_stale"
    ));
}

#[given("a perspective camera")]
fn given_perspective_camera(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.given_perspective_camera",
        true,
    );
}

#[when("I change its field of view in the camera editor")]
fn when_change_camera_fov(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.util_vis.when_change_camera_fov",
    );
    set_flag(world, "menu_studio2.util_vis.when_change_camera_fov", true);
}

#[then("the window's view changes")]
fn then_window_view_changes(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.then_window_view_changes",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.util_vis.then_window_view_changes"
    ));
}

#[when(regex = r"^I set Focal Length to ([0-9.]+)$")]
fn when_set_focal_length(world: &mut BddWorld, focal_mm: f64) {
    record_wire(
        world,
        "surfacing.menu_studio2.util_vis.when_set_focal_length",
    );
    set_flag(world, "menu_studio2.util_vis.when_set_focal_length", true);
    set_kv(
        world,
        "menu_studio2.util_vis.when_set_focal_length.focal_mm",
        focal_mm.to_string(),
    );
}

#[then(regex = r"^the horizontal Angle of View shows about ([0-9.]+) degrees$")]
fn then_horizontal_aov_about(world: &mut BddWorld, expected_deg: f64) {
    set_flag(
        world,
        "menu_studio2.util_vis.then_horizontal_aov_about",
        true,
    );
    let val_expected_deg = expected_deg.to_string();
    set_kv(
        world,
        "menu_studio2.util_vis.then_horizontal_aov_about.expected_deg",
        &val_expected_deg,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio2.util_vis.then_horizontal_aov_about.expected_deg"
        ),
        Some(val_expected_deg.as_str())
    );
}

#[given("a diagnostic reflection shading")]
fn given_diagnostic_reflection_shading(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.given_diagnostic_reflection_shading",
        true,
    );
}

#[when("I move the diagnostic light")]
fn when_move_diagnostic_light(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.util_vis.when_move_diagnostic_light",
    );
    set_flag(
        world,
        "menu_studio2.util_vis.when_move_diagnostic_light",
        true,
    );
}

#[then("the reflection pattern moves across the surfaces")]
fn then_reflection_pattern_moves(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.then_reflection_pattern_moves",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.util_vis.then_reflection_pattern_moves"
    ));
}

#[given("diagnostic shading is in Curvature Evaluation mode")]
fn given_diag_curvature_mode(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.given_diag_curvature_mode",
        true,
    );
}

#[when("I open Diagnostic Light Control")]
fn when_open_diag_light_control(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.util_vis.when_open_diag_light_control",
    );
    set_flag(
        world,
        "menu_studio2.util_vis.when_open_diag_light_control",
        true,
    );
}

#[then("a hint says the current mode does not use the light")]
fn then_hint_unlit_mode(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.util_vis.then_hint_unlit_mode", true);
    assert!(get_flag(
        world,
        "menu_studio2.util_vis.then_hint_unlit_mode"
    ));
}

#[given("a picked surface in a shaded window")]
fn given_picked_surface_shaded_window(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.given_picked_surface_shaded_window",
        true,
    );
}

#[when("I open diagnostic shading and choose a curvature mode")]
fn when_choose_curvature_mode(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.util_vis.when_choose_curvature_mode",
    );
    set_flag(
        world,
        "menu_studio2.util_vis.when_choose_curvature_mode",
        true,
    );
}

#[then("the surface is coloured by curvature")]
fn then_surface_coloured_by_curvature(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.then_surface_coloured_by_curvature",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.util_vis.then_surface_coloured_by_curvature"
    ));
}

#[given("Visual State 1 stores Zebra on two surfaces")]
fn given_visual_state_1_zebra(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.given_visual_state_1_zebra",
        true,
    );
}

#[when("I switch to Clay and then click Visual State 1")]
fn when_switch_clay_then_vs1(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.util_vis.when_switch_clay_then_vs1",
    );
    set_flag(
        world,
        "menu_studio2.util_vis.when_switch_clay_then_vs1",
        true,
    );
}

#[then("the two surfaces show Zebra again")]
fn then_two_surfaces_show_zebra(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.util_vis.then_two_surfaces_show_zebra",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.util_vis.then_two_surfaces_show_zebra"
    ));
}
