// SPDX-License-Identifier: GPL-2.0-only
//! Steps for system diagnostics, tool resets, cameras, and diagnostic shading (#4304).

use super::shown::{assert_new_colour, assert_same_colour, remember_colour};
use crate::steps::advanced_surfacing::{
    audit::{
        collections::{add_flat_patch, create_set_of_panels},
        drawn_panels::{click_panel, look_down_at},
        notes::{recall, remember},
    },
    eval::blackbox::ensure_part_doc,
    shared::{click_ui_widget, exec_cmd, list_model_features, start_named_tool},
    tool_windows::{enter, fill_field, fill_tool, open_tool, window_opens},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    types::PERSPECTIVE_PROJECTION,
    wire::{CameraView, SetCameraArgs},
};

/// Two tools, each with a field that has a default value.
const CHANGED_TOOLS: [(&str, &str); 2] = [
    ("Surface Fillet", "Radius or Chord"),
    ("Surface Offset", "Distance"),
];
const KEPT_OPTION: (&str, &str) = ("Checkpoint", "Max File before Overwrite");
const AO_SURFACE: &str = "OccludedSurface";
const DIAGNOSED: [&str; 2] = ["Diagnosed1", "Diagnosed2"];

fn model_surfaces(world: &BddWorld) -> Vec<String> {
    let features = list_model_features(world).into_iter();
    features.map(|feature| feature.name).collect()
}

fn live_camera(world: &BddWorld) -> CameraView {
    let client = world.client().expect("wire client");
    client.view().camera().expect("view.camera")
}

#[given("a machine with an integrated and a discrete GPU rendering on the discrete one")]
fn given_dual_gpu_machine(world: &mut BddWorld) {
    let count = display_controllers();
    assert!(
        count >= 2,
        "this machine has {count} graphics card, expected 2"
    );
    ensure_part_doc(world);
}

/// The display controllers on the PCI bus; their class starts with 0x03.
fn display_controllers() -> usize {
    let devices = std::fs::read_dir("/sys/bus/pci/devices").expect("the PCI devices");
    let class = |device: std::io::Result<std::fs::DirEntry>| {
        std::fs::read_to_string(device.expect("a PCI device").path().join("class")).ok()
    };
    let classes = devices.filter_map(class);
    classes.filter(|class| class.starts_with("0x03")).count()
}

#[when(regex = r"^I open [Ss]ystem [Dd]iagnostics$")]
fn when_open_system_diagnostics(world: &mut BddWorld) {
    open_tool(world, "System Diagnostics");
}

#[then("graphics card and driver details are shown")]
fn then_gpu_and_driver_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Graphics Card: ", "Driver: "]);
    expect::text_absent(world, &["unavailable"]);
}

#[then(r#"the discrete GPU is marked "(active)""#)]
fn then_discrete_gpu_active(world: &mut BddWorld) {
    expect::text_shown(world, &["(active)"]);
}

#[given("several tools with changed options")]
fn given_tools_with_changed_options(world: &mut BddWorld) {
    ensure_part_doc(world);
    for (tool, field) in CHANGED_TOOLS {
        open_tool(world, tool);
        let default = expect::number_in_field(world, field);
        remember(world, tool, &[default]);
        enter(world, field, "7.5 mm");
        click_ui_widget(world, "Cancel");
    }
    // OK keeps this option for the next start, thus only a reset gives the old value again.
    let (tool, field) = KEPT_OPTION;
    open_tool(world, tool);
    let default = expect::number_in_field(world, field);
    remember(world, tool, &[default]);
    fill_field(world, field, "7");
    click_ui_widget(world, "OK");
    open_tool(world, tool);
    expect::field_value(world, field, "7");
    click_ui_widget(world, "Cancel");
}

#[when("I reset all tool options")]
fn when_reset_all_tool_options(world: &mut BddWorld) {
    start_named_tool(world, "Reset All Tool Options");
}

#[then("each tool shows its default options")]
fn then_each_tool_default_options(world: &mut BddWorld) {
    for (tool, field) in CHANGED_TOOLS.into_iter().chain([KEPT_OPTION]) {
        open_tool(world, tool);
        let read = expect::number_in_field(world, field);
        assert_eq!([read], recall(world, tool)[..], "{field:?} of {tool:?}");
        click_ui_widget(world, "Cancel");
    }
}

#[when("I click Factory Reset")]
fn when_click_factory_reset(world: &mut BddWorld) {
    open_tool(world, "Tool Resets");
    click_ui_widget(world, "Factory Reset");
}

#[then("a confirmation dialog appears before anything is reset")]
fn then_confirmation_dialog_appears(world: &mut BddWorld) {
    window_opens(world, &["Factory Reset"]);
    expect::widget_enabled(world, &["OK", "Cancel"], true);
}

#[when("I compute ambient occlusion")]
fn when_compute_ao(world: &mut BddWorld) {
    for name in model_surfaces(world) {
        remember_colour(world, &name);
    }
    start_named_tool(world, "Ambient Occlusion");
}

#[then("creases and cavities appear darker")]
fn then_creases_darker(world: &mut BddWorld) {
    let names = model_surfaces(world);
    assert!(!names.is_empty(), "expected a shaded model");
    for name in names {
        assert_new_colour(world, &name);
    }
}

#[given("AO has been computed on a surface")]
fn given_ao_computed(world: &mut BddWorld) {
    add_flat_patch(world, AO_SURFACE, [0.0, 10.0], [0.0, 10.0]);
    start_named_tool(world, "Ambient Occlusion");
}

#[when("I move a CV on that surface")]
fn when_move_cv_on_ao_surface(world: &mut BddWorld) {
    fill_tool(world, "CV Sculpt", &[("Along Normal", "5 mm")]);
}

#[then("the surface's AO is marked stale")]
fn then_ao_marked_stale(world: &mut BddWorld) {
    expect::text_shown(world, &[AO_SURFACE, "stale"]);
}

#[given("a perspective camera")]
fn given_perspective_camera(world: &mut BddWorld) {
    ensure_part_doc(world);
    look_down_at(world, [0.0; 3]);
    let camera = live_camera(world);
    let client = world.client().expect("wire client");
    let perspective = SetCameraArgs {
        eye: camera.eye,
        target: camera.target,
        up: camera.up,
        fov: camera.fov,
        projection: PERSPECTIVE_PROJECTION,
        ..Default::default()
    };
    client
        .view()
        .set_camera(&perspective)
        .expect("view.setCamera");
    remember(world, "field-of-view", &[camera.fov]);
}

#[when("I change its field of view in the camera editor")]
fn when_change_camera_fov(world: &mut BddWorld) {
    fill_tool(world, "Camera Editor", &[("Angle of View", "60 deg")]);
}

#[then("the window's view changes")]
fn then_window_view_changes(world: &mut BddWorld) {
    // The editor has the horizontal angle of a film of 36 x 24 mm, and the API the vertical one.
    let wanted = 2.0 * (30.0_f64.to_radians().tan() * 24.0 / 36.0).atan();
    let (read, wanted) = (live_camera(world).fov.to_degrees(), wanted.to_degrees());
    assert!(
        (read - wanted).abs() < 1e-6,
        "expected {wanted} degrees, got {read}"
    );
    let before = recall(world, "field-of-view")[0].to_degrees();
    assert!(
        (read - before).abs() > 1.0,
        "expected a new view, got {before}"
    );
}

#[when(regex = r"^I set Focal Length to ([0-9.]+)$")]
fn when_set_focal_length(world: &mut BddWorld, focal_mm: f64) {
    open_tool(world, "Camera Editor");
    enter(world, "Focal Length", &focal_mm.to_string());
}

#[then(regex = r"^the horizontal Angle of View shows about ([0-9.]+) degrees$")]
fn then_horizontal_aov_about(world: &mut BddWorld, expected_deg: f64) {
    let read = expect::number_in_field(world, "Angle of View");
    assert!(
        (read - expected_deg).abs() < 0.1,
        "expected about {expected_deg} degrees, got {read}"
    );
}

#[given("a diagnostic reflection shading")]
fn given_diagnostic_reflection_shading(world: &mut BddWorld) {
    add_flat_patch(world, DIAGNOSED[0], [0.0, 10.0], [0.0, 10.0]);
    exec_cmd(world, "Inspect.Zebra");
    remember_colour(world, DIAGNOSED[0]);
}

#[when("I move the diagnostic light")]
fn when_move_diagnostic_light(world: &mut BddWorld) {
    open_tool(world, "Diagnostic Light Control");
    enter(world, "Azimuth", "45 deg");
}

#[then("the reflection pattern moves across the surfaces")]
fn then_reflection_pattern_moves(world: &mut BddWorld) {
    assert_new_colour(world, DIAGNOSED[0]);
}

#[given("diagnostic shading is in Curvature Evaluation mode")]
fn given_diag_curvature_mode(world: &mut BddWorld) {
    add_flat_patch(world, DIAGNOSED[0], [0.0, 10.0], [0.0, 10.0]);
    exec_cmd(world, "Inspect.GaussianCurvature");
}

#[when("I open Diagnostic Light Control")]
fn when_open_diag_light_control(world: &mut BddWorld) {
    start_named_tool(world, "Diagnostic Light Control");
}

#[then("a hint says the current mode does not use the light")]
fn then_hint_unlit_mode(world: &mut BddWorld) {
    expect::text_shown(world, &["does not use the light"]);
}

#[given("a picked surface in a shaded window")]
fn given_picked_surface_shaded_window(world: &mut BddWorld) {
    add_flat_patch(world, DIAGNOSED[0], [0.0, 10.0], [0.0, 10.0]);
    remember_colour(world, DIAGNOSED[0]);
    click_panel(world, DIAGNOSED[0]);
}

#[when("I open diagnostic shading and choose a curvature mode")]
fn when_choose_curvature_mode(world: &mut BddWorld) {
    exec_cmd(world, "Inspect.GaussianCurvature");
}

#[then("the surface is coloured by curvature")]
fn then_surface_coloured_by_curvature(world: &mut BddWorld) {
    expect::browser_rows(world, &["Gaussian Curvature"], true);
    assert_new_colour(world, DIAGNOSED[0]);
}

#[given("Visual State 1 stores Zebra on two surfaces")]
fn given_visual_state_1_zebra(world: &mut BddWorld) {
    create_set_of_panels(world, "ZebraSurfaces", &DIAGNOSED);
    exec_cmd(world, "Inspect.Zebra");
    open_tool(world, "Diagnostic Shading");
    click_ui_widget(world, "Store Visual State 1");
    for name in DIAGNOSED {
        remember_colour(world, name);
    }
}

#[when("I switch to Clay and then click Visual State 1")]
fn when_switch_clay_then_vs1(world: &mut BddWorld) {
    click_ui_widget(world, "Clay");
    for name in DIAGNOSED {
        assert_new_colour(world, name);
    }
    click_ui_widget(world, "Visual State 1");
}

#[then("the two surfaces show Zebra again")]
fn then_two_surfaces_show_zebra(world: &mut BddWorld) {
    for name in DIAGNOSED {
        assert_same_colour(world, name);
    }
}
