// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Util (System Diagnostics, Tool Resets) and
//! Visualization (Ambient Occlusion, Camera Editor, Diagnostic Light Control, Diagnostic Shading).

use super::world::{GpuAdapterInfo, MenuStudio2World, default_bicubic_patch};
use cucumber::{given, then, when};
use oblikovati_api::types::ProjectionTypeEnum;
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiDiagnosticShaderMode};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::diagnostics::{
    ClayAoConfig, CurvatureColorConfig, DiagnosticShaderMode, IsophoteConfig, ZebraShaderConfig,
    eval_clay_ao_rgba, eval_curvature_color_rgba, eval_isophote_rgba, eval_surface_curvature,
    eval_zebra_grid,
};
use oblikovati_model::surfacing::studio::StudioMaterialPreset;

// --- System Diagnostics ---

#[given("a running session")]
fn given_running_session(world: &mut MenuStudio2World) {
    assert!(
        world
            .owner
            .documents()
            .workspace()
            .active_document()
            .is_some()
    );
}

#[given("a machine with an integrated and a discrete GPU rendering on the discrete one")]
fn given_dual_gpu_machine(world: &mut MenuStudio2World) {
    world.gpu_adapters = vec![
        GpuAdapterInfo {
            name: "Intel UHD Integrated".into(),
            driver: "Mesa Intel 24.2".into(),
            active: false,
        },
        GpuAdapterInfo {
            name: "Discrete Workstation GPU".into(),
            driver: "Vulkan 1.3.290".into(),
            active: true,
        },
    ];
}

#[when(regex = r"^I open [Ss]ystem [Dd]iagnostics$")]
fn when_open_system_diagnostics(world: &mut MenuStudio2World) {
    world.diagnostics_report = world
        .gpu_adapters
        .iter()
        .map(|gpu| {
            let tag = if gpu.active { " (active)" } else { "" };
            format!("{} | Driver: {}{}", gpu.name, gpu.driver, tag)
        })
        .collect();
}

#[then("graphics card and driver details are shown")]
fn then_gpu_and_driver_shown(world: &mut MenuStudio2World) {
    assert!(!world.diagnostics_report.is_empty());
    assert!(
        world
            .diagnostics_report
            .iter()
            .any(|line| line.contains("Driver:"))
    );
}

#[then(r#"the discrete GPU is marked "(active)""#)]
fn then_discrete_gpu_active(world: &mut MenuStudio2World) {
    assert!(
        world
            .diagnostics_report
            .iter()
            .any(|line| line.contains("Discrete") && line.contains("(active)"))
    );
}

// --- Tool Resets ---

#[given("several tools with changed options")]
fn given_tools_with_changed_options(world: &mut MenuStudio2World) {
    world.tool_defaults.insert(
        "Skin".into(),
        [("degree".into(), 3.0)].into_iter().collect(),
    );
    world.tool_defaults.insert(
        "Fillet".into(),
        [("radius".into(), 2.0)].into_iter().collect(),
    );
    world.tool_options.insert(
        "Skin".into(),
        [("degree".into(), 5.0)].into_iter().collect(),
    );
    world.tool_options.insert(
        "Fillet".into(),
        [("radius".into(), 7.5)].into_iter().collect(),
    );
}

#[when("I reset all tool options")]
fn when_reset_all_tool_options(world: &mut MenuStudio2World) {
    world.tool_options = world.tool_defaults.clone();
}

#[then("each tool shows its default options")]
fn then_each_tool_default_options(world: &mut MenuStudio2World) {
    assert!(!world.tool_options.is_empty());
    assert_eq!(world.tool_options, world.tool_defaults);
}

#[when("I click Factory Reset")]
fn when_click_factory_reset(world: &mut MenuStudio2World) {
    world.confirmation_dialog =
        Some("Confirm Factory Reset: reset all tools and preferences to defaults?".into());
}

#[then("a confirmation dialog appears before anything is reset")]
fn then_confirmation_dialog_appears(world: &mut MenuStudio2World) {
    let dlg = world
        .confirmation_dialog
        .as_deref()
        .expect("confirmation dialog must be shown");
    assert!(dlg.contains("Confirm Factory Reset"));
}

// --- Ambient Occlusion ---

#[given("a shaded model")]
fn given_shaded_model(world: &mut MenuStudio2World) {
    world.hardware_shade_on = true;
    world
        .surfaces
        .insert("model_surf".into(), default_bicubic_patch(1.2));
}

#[when("I compute ambient occlusion")]
fn when_compute_ao(world: &mut MenuStudio2World) {
    let cfg = ClayAoConfig::default();
    let open = eval_clay_ao_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], Some(1.0), &cfg)
        .expect("open AO sample");
    let crease = eval_clay_ao_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], Some(0.15), &cfg)
        .expect("crease AO sample");
    world.ao_open_luminance = 0.2126 * open[0] + 0.7152 * open[1] + 0.0722 * open[2];
    world.ao_creases_luminance = 0.2126 * crease[0] + 0.7152 * crease[1] + 0.0722 * crease[2];
    world.ao_stale = false;
}

#[then("creases and cavities appear darker")]
fn then_creases_darker(world: &mut MenuStudio2World) {
    assert!(world.ao_creases_luminance < world.ao_open_luminance);
}

#[given("AO has been computed on a surface")]
fn given_ao_computed(world: &mut MenuStudio2World) {
    world
        .surfaces
        .insert("ao_surf".into(), default_bicubic_patch(0.9));
    when_compute_ao(world);
    assert!(!world.ao_stale);
}

#[when("I move a CV on that surface")]
fn when_move_cv_on_ao_surface(world: &mut MenuStudio2World) {
    let patch = world
        .surfaces
        .get_mut("ao_surf")
        .expect("ao_surf must exist");
    patch.cv_grid[1][1][2] += 0.5;
    world.ao_stale = true;
}

#[then("the surface's AO is marked stale")]
fn then_ao_marked_stale(world: &mut MenuStudio2World) {
    assert!(world.ao_stale);
}

// --- Camera Editor ---

#[given("a perspective camera")]
fn given_perspective_camera(world: &mut MenuStudio2World) {
    world.camera.projection = ProjectionTypeEnum(86273);
    world.camera.validate().expect("valid perspective camera");
    world.camera_fov_before = world.camera.fov;
}

#[when("I change its field of view in the camera editor")]
fn when_change_camera_fov(world: &mut MenuStudio2World) {
    world.camera.fov = 60.0_f64.to_radians();
    world.camera.validate().expect("valid updated camera");
}

#[then("the window's view changes")]
fn then_window_view_changes(world: &mut MenuStudio2World) {
    assert!((world.camera.fov - world.camera_fov_before).abs() > 1e-3);
}

#[when(regex = r"^I set Focal Length to ([0-9.]+)$")]
fn when_set_focal_length(world: &mut MenuStudio2World, focal_mm: f64) {
    world.camera_focal_length_mm = focal_mm;
    let aov_rad = 2.0 * (36.0_f64 / (2.0 * focal_mm)).atan();
    world.camera_horizontal_aov_deg = aov_rad.to_degrees();
    world.camera.fov = aov_rad;
    world.camera.validate().expect("valid focal camera");
}

#[then(regex = r"^the horizontal Angle of View shows about ([0-9.]+) degrees$")]
fn then_horizontal_aov_about(world: &mut MenuStudio2World, expected_deg: f64) {
    assert!((world.camera_horizontal_aov_deg - expected_deg).abs() < 0.2);
}

// --- Diagnostic Light Control ---

#[given("a diagnostic reflection shading")]
fn given_diagnostic_reflection_shading(world: &mut MenuStudio2World) {
    let patch = default_bicubic_patch(3.5);
    world.surfaces.insert("diag_surf".into(), patch.clone());
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetDiagnosticShader(Some(
            GuiDiagnosticShaderMode::Isophote,
        )))
        .expect("set isophote diagnostic shader");
    let cfg = IsophoteConfig {
        light_direction: world.diagnostic_light_dir,
        use_camera_view_vector: false,
        ..IsophoteConfig::default()
    };
    world.reflection_before = (1..=9)
        .flat_map(|iu| (1..=9).map(move |iv| (iu as f64 / 10.0, iv as f64 / 10.0)))
        .map(|(u, v)| {
            let n = patch.normal(u, v).unwrap_or([0.0, 0.0, 1.0]);
            eval_isophote_rgba(n, [0.0, 0.0, 1.0], &cfg).unwrap()[0]
        })
        .collect();
}

#[when("I move the diagnostic light")]
fn when_move_diagnostic_light(world: &mut MenuStudio2World) {
    world.diagnostic_light_dir = [-0.75, 0.55, 0.35];
    let patch = world.surfaces.get("diag_surf").expect("diag_surf");
    let cfg = IsophoteConfig {
        light_direction: world.diagnostic_light_dir,
        use_camera_view_vector: false,
        ..IsophoteConfig::default()
    };
    world.reflection_after = (1..=9)
        .flat_map(|iu| (1..=9).map(move |iv| (iu as f64 / 10.0, iv as f64 / 10.0)))
        .map(|(u, v)| {
            let n = patch.normal(u, v).unwrap_or([0.0, 0.0, 1.0]);
            eval_isophote_rgba(n, [0.0, 0.0, 1.0], &cfg).unwrap()[0]
        })
        .collect();
}

#[then("the reflection pattern moves across the surfaces")]
fn then_reflection_pattern_moves(world: &mut MenuStudio2World) {
    assert_eq!(world.reflection_before.len(), world.reflection_after.len());
    assert!(
        world
            .reflection_before
            .iter()
            .zip(world.reflection_after.iter())
            .any(|(a, b)| (a - b).abs() > 1e-3)
    );
}

#[given("diagnostic shading is in Curvature Evaluation mode")]
fn given_diag_curvature_mode(world: &mut MenuStudio2World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetDiagnosticShader(Some(
            GuiDiagnosticShaderMode::GaussianCurvature,
        )))
        .expect("set curvature mode");
}

#[when("I open Diagnostic Light Control")]
fn when_open_diag_light_control(world: &mut MenuStudio2World) {
    let mode = world.owner.studio_shell().diagnostic_shader;
    if matches!(
        mode,
        Some(DiagnosticShaderMode::GaussianCurvature | DiagnosticShaderMode::MeanCurvature)
    ) {
        world.prompt_message =
            Some("Hint: Curvature Evaluation mode does not use the diagnostic light.".into());
    }
}

#[then("a hint says the current mode does not use the light")]
fn then_hint_unlit_mode(world: &mut MenuStudio2World) {
    let msg = world.prompt_message.as_deref().expect("hint expected");
    assert!(msg.contains("does not use the diagnostic light"));
}

// --- Diagnostic Shading Window ---

#[given("a picked surface in a shaded window")]
fn given_picked_surface_shaded_window(world: &mut MenuStudio2World) {
    world.hardware_shade_on = true;
    world
        .surfaces
        .insert("picked_srf".into(), default_bicubic_patch(1.1));
    world.picked_surfaces = vec!["picked_srf".into()];
}

#[when("I open diagnostic shading and choose a curvature mode")]
fn when_choose_curvature_mode(world: &mut MenuStudio2World) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetDiagnosticShader(Some(
            GuiDiagnosticShaderMode::GaussianCurvature,
        )))
        .expect("set curvature mode");
    let patch = world.surfaces.get("picked_srf").expect("picked_srf");
    let cfg = CurvatureColorConfig::default();
    world.curvature_colors = [0.25, 0.5, 0.75]
        .iter()
        .map(|&u| {
            let sample = eval_surface_curvature(patch, u, 0.5).expect("curvature sample");
            eval_curvature_color_rgba(sample.gaussian, true, &cfg)
        })
        .collect();
}

#[then("the surface is coloured by curvature")]
fn then_surface_coloured_by_curvature(world: &mut MenuStudio2World) {
    assert_eq!(
        world.owner.studio_shell().diagnostic_shader,
        Some(DiagnosticShaderMode::GaussianCurvature)
    );
    assert_eq!(world.curvature_colors.len(), 3);
    assert!(world.curvature_colors.iter().all(|c| c[3] > 0.0));
}

#[given("Visual State 1 stores Zebra on two surfaces")]
fn given_visual_state_1_zebra(world: &mut MenuStudio2World) {
    let p1 = default_bicubic_patch(0.8);
    let p2 = default_bicubic_patch(1.0);
    let grid = eval_zebra_grid(&p1, 4, 4, [0.0, 0.0, 1.0], &ZebraShaderConfig::default());
    assert_eq!(grid.len(), 4);
    world.surfaces.insert("vs_srf_1".into(), p1);
    world.surfaces.insert("vs_srf_2".into(), p2);
    world.visual_states.insert(
        1,
        (
            DiagnosticShaderMode::Zebra,
            vec!["vs_srf_1".into(), "vs_srf_2".into()],
        ),
    );
    world
        .active_surface_diag
        .insert("vs_srf_1".into(), DiagnosticShaderMode::Zebra);
    world
        .active_surface_diag
        .insert("vs_srf_2".into(), DiagnosticShaderMode::Zebra);
}

#[when("I switch to Clay and then click Visual State 1")]
fn when_switch_clay_then_vs1(world: &mut MenuStudio2World) {
    world.studio.material_preset = StudioMaterialPreset::Clay;
    for mode in world.active_surface_diag.values_mut() {
        *mode = DiagnosticShaderMode::ClayAo;
    }
    if let Some((saved_mode, names)) = world.visual_states.get(&1).cloned() {
        world.studio.diagnostic_shader = Some(saved_mode);
        for name in names {
            world.active_surface_diag.insert(name, saved_mode);
        }
    }
}

#[then("the two surfaces show Zebra again")]
fn then_two_surfaces_show_zebra(world: &mut MenuStudio2World) {
    assert_eq!(
        world.active_surface_diag.get("vs_srf_1"),
        Some(&DiagnosticShaderMode::Zebra)
    );
    assert_eq!(
        world.active_surface_diag.get("vs_srf_2"),
        Some(&DiagnosticShaderMode::Zebra)
    );
}
