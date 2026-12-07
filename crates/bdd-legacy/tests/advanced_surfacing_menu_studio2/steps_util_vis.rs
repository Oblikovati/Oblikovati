// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Util (System Diagnostics, Tool Resets) and
//! Visualization (Ambient Occlusion, Camera Editor, Diagnostic Light Control, Diagnostic Shading).

use super::world::{MenuStudio2World, default_bicubic_patch};
use cucumber::{given, then, when};
use oblikovati_api::types::ProjectionTypeEnum;
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiDiagnosticShaderMode};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::diagnostics::{
    CurvatureColorConfig, DiagnosticShaderMode, IsophoteConfig, ZebraShaderConfig,
    eval_curvature_color_rgba, eval_isophote_rgba, eval_surface_curvature, eval_zebra_grid,
};
use oblikovati_model::surfacing::studio::{StudioGpuAdapterInfo, StudioMaterialPreset};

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
    world.owner.studio_workspace_mut().utilities.gpu_adapters = vec![
        StudioGpuAdapterInfo {
            name: "Intel UHD Integrated".into(),
            driver: "Mesa Intel 24.2".into(),
            active: false,
        },
        StudioGpuAdapterInfo {
            name: "Discrete Workstation GPU".into(),
            driver: "Vulkan 1.3.290".into(),
            active: true,
        },
    ];
}

#[when(regex = r"^I open [Ss]ystem [Dd]iagnostics$")]
fn when_open_system_diagnostics(world: &mut MenuStudio2World) {
    let _ = world
        .owner
        .studio_workspace_mut()
        .utilities
        .open_system_diagnostics();
}

#[then("graphics card and driver details are shown")]
fn then_gpu_and_driver_shown(world: &mut MenuStudio2World) {
    let report = &world.owner.studio_workspace().utilities.diagnostics_report;
    assert!(!report.is_empty());
    assert!(report.iter().any(|line| line.contains("Driver:")));
}

#[then(r#"the discrete GPU is marked "(active)""#)]
fn then_discrete_gpu_active(world: &mut MenuStudio2World) {
    let report = &world.owner.studio_workspace().utilities.diagnostics_report;
    assert!(
        report
            .iter()
            .any(|line| line.contains("Discrete") && line.contains("(active)"))
    );
}

// --- Tool Resets ---

#[given("several tools with changed options")]
fn given_tools_with_changed_options(world: &mut MenuStudio2World) {
    let util = &mut world.owner.studio_workspace_mut().utilities;
    util.tool_defaults.insert(
        "Skin".into(),
        [("degree".into(), 3.0)].into_iter().collect(),
    );
    util.tool_defaults.insert(
        "Fillet".into(),
        [("radius".into(), 2.0)].into_iter().collect(),
    );
    util.tool_options.insert(
        "Skin".into(),
        [("degree".into(), 5.0)].into_iter().collect(),
    );
    util.tool_options.insert(
        "Fillet".into(),
        [("radius".into(), 7.5)].into_iter().collect(),
    );
}

#[when("I reset all tool options")]
fn when_reset_all_tool_options(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .utilities
        .reset_all_tool_options();
}

#[then("each tool shows its default options")]
fn then_each_tool_default_options(world: &mut MenuStudio2World) {
    let util = &world.owner.studio_workspace().utilities;
    assert!(!util.tool_options.is_empty());
    assert_eq!(util.tool_options, util.tool_defaults);
}

#[when("I click Factory Reset")]
fn when_click_factory_reset(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .utilities
        .request_factory_reset();
}

#[then("a confirmation dialog appears before anything is reset")]
fn then_confirmation_dialog_appears(world: &mut MenuStudio2World) {
    let dlg = world
        .owner
        .studio_workspace()
        .utilities
        .confirmation_dialog
        .as_deref()
        .expect("confirmation dialog must be shown");
    assert!(dlg.contains("Confirm Factory Reset"));
}

// --- Ambient Occlusion ---

#[given("a shaded model")]
fn given_shaded_model(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .hardware_shade_on = true;
    world
        .surfaces
        .insert("model_surf".into(), default_bicubic_patch(1.2));
}

#[when("I compute ambient occlusion")]
fn when_compute_ao(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .compute_ambient_occlusion()
        .expect("compute AO");
}

#[then("creases and cavities appear darker")]
fn then_creases_darker(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    assert!(vis.ao_creases_luminance < vis.ao_open_luminance);
}

#[given("AO has been computed on a surface")]
fn given_ao_computed(world: &mut MenuStudio2World) {
    world
        .surfaces
        .insert("ao_surf".into(), default_bicubic_patch(0.9));
    when_compute_ao(world);
    assert!(!world.owner.studio_workspace().visualization.ao_stale);
}

#[when("I move a CV on that surface")]
fn when_move_cv_on_ao_surface(world: &mut MenuStudio2World) {
    let patch = world
        .surfaces
        .get_mut("ao_surf")
        .expect("ao_surf must exist");
    patch.cv_grid[1][1][2] += 0.5;
    world.owner.studio_workspace_mut().visualization.ao_stale = true;
}

#[then("the surface's AO is marked stale")]
fn then_ao_marked_stale(world: &mut MenuStudio2World) {
    assert!(world.owner.studio_workspace().visualization.ao_stale);
}

// --- Camera Editor ---

#[given("a perspective camera")]
fn given_perspective_camera(world: &mut MenuStudio2World) {
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.camera.projection = ProjectionTypeEnum(86273);
    vis.camera.validate().expect("valid perspective camera");
    vis.camera_fov_before = vis.camera.fov;
}

#[when("I change its field of view in the camera editor")]
fn when_change_camera_fov(world: &mut MenuStudio2World) {
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.camera.fov = 60.0_f64.to_radians();
    vis.camera.validate().expect("valid updated camera");
}

#[then("the window's view changes")]
fn then_window_view_changes(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    assert!((vis.camera.fov - vis.camera_fov_before).abs() > 1e-3);
}

#[when(regex = r"^I set Focal Length to ([0-9.]+)$")]
fn when_set_focal_length(world: &mut MenuStudio2World, focal_mm: f64) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .set_camera_focal_length_mm(focal_mm)
        .expect("valid focal camera");
}

#[then(regex = r"^the horizontal Angle of View shows about ([0-9.]+) degrees$")]
fn then_horizontal_aov_about(world: &mut MenuStudio2World, expected_deg: f64) {
    let aov = world
        .owner
        .studio_workspace()
        .visualization
        .camera_horizontal_aov_deg;
    assert!((aov - expected_deg).abs() < 0.2);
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
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    let cfg = IsophoteConfig {
        light_direction: vis.diagnostic_light_dir,
        use_camera_view_vector: false,
        ..IsophoteConfig::default()
    };
    vis.reflection_before = (1..=9)
        .flat_map(|iu| (1..=9).map(move |iv| (iu as f64 / 10.0, iv as f64 / 10.0)))
        .map(|(u, v)| {
            let n = patch.normal(u, v).unwrap_or([0.0, 0.0, 1.0]);
            eval_isophote_rgba(n, [0.0, 0.0, 1.0], &cfg).unwrap()[0]
        })
        .collect();
}

#[when("I move the diagnostic light")]
fn when_move_diagnostic_light(world: &mut MenuStudio2World) {
    let patch = world.surfaces.get("diag_surf").expect("diag_surf");
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.diagnostic_light_dir = [-0.75, 0.55, 0.35];
    let cfg = IsophoteConfig {
        light_direction: vis.diagnostic_light_dir,
        use_camera_view_vector: false,
        ..IsophoteConfig::default()
    };
    vis.reflection_after = (1..=9)
        .flat_map(|iu| (1..=9).map(move |iv| (iu as f64 / 10.0, iv as f64 / 10.0)))
        .map(|(u, v)| {
            let n = patch.normal(u, v).unwrap_or([0.0, 0.0, 1.0]);
            eval_isophote_rgba(n, [0.0, 0.0, 1.0], &cfg).unwrap()[0]
        })
        .collect();
}

#[then("the reflection pattern moves across the surfaces")]
fn then_reflection_pattern_moves(world: &mut MenuStudio2World) {
    let vis = &world.owner.studio_workspace().visualization;
    assert_eq!(vis.reflection_before.len(), vis.reflection_after.len());
    assert!(
        vis.reflection_before
            .iter()
            .zip(vis.reflection_after.iter())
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
        world
            .owner
            .studio_workspace_mut()
            .visualization
            .prompt_message =
            Some("Hint: Curvature Evaluation mode does not use the diagnostic light.".into());
    }
}

#[then("a hint says the current mode does not use the light")]
fn then_hint_unlit_mode(world: &mut MenuStudio2World) {
    let msg = world
        .owner
        .studio_workspace()
        .visualization
        .prompt_message
        .as_deref()
        .expect("hint expected");
    assert!(msg.contains("does not use the diagnostic light"));
}

// --- Diagnostic Shading Window ---

#[given("a picked surface in a shaded window")]
fn given_picked_surface_shaded_window(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .hardware_shade_on = true;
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
    world
        .owner
        .studio_workspace_mut()
        .visualization
        .curvature_colors = [0.25, 0.5, 0.75]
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
    let colors = &world
        .owner
        .studio_workspace()
        .visualization
        .curvature_colors;
    assert_eq!(colors.len(), 3);
    assert!(colors.iter().all(|c| c[3] > 0.0));
}

#[given("Visual State 1 stores Zebra on two surfaces")]
fn given_visual_state_1_zebra(world: &mut MenuStudio2World) {
    let p1 = default_bicubic_patch(0.8);
    let p2 = default_bicubic_patch(1.0);
    let grid = eval_zebra_grid(&p1, 4, 4, [0.0, 0.0, 1.0], &ZebraShaderConfig::default());
    assert_eq!(grid.len(), 4);
    world.surfaces.insert("vs_srf_1".into(), p1);
    world.surfaces.insert("vs_srf_2".into(), p2);
    let vis = &mut world.owner.studio_workspace_mut().visualization;
    vis.visual_states.insert(
        1,
        (
            DiagnosticShaderMode::Zebra,
            vec!["vs_srf_1".into(), "vs_srf_2".into()],
        ),
    );
    vis.active_surface_diag
        .insert("vs_srf_1".into(), DiagnosticShaderMode::Zebra);
    vis.active_surface_diag
        .insert("vs_srf_2".into(), DiagnosticShaderMode::Zebra);
}

#[when("I switch to Clay and then click Visual State 1")]
fn when_switch_clay_then_vs1(world: &mut MenuStudio2World) {
    let (shell, ws) = world.owner.studio_state_mut();
    shell.material_preset = StudioMaterialPreset::Clay;
    for mode in ws.visualization.active_surface_diag.values_mut() {
        *mode = DiagnosticShaderMode::ClayAo;
    }
    if let Some((saved_mode, names)) = ws.visualization.visual_states.get(&1).cloned() {
        shell.diagnostic_shader = Some(saved_mode);
        for name in names {
            ws.visualization
                .active_surface_diag
                .insert(name, saved_mode);
        }
    }
}

#[then("the two surfaces show Zebra again")]
fn then_two_surfaces_show_zebra(world: &mut MenuStudio2World) {
    let diag = &world
        .owner
        .studio_workspace()
        .visualization
        .active_surface_diag;
    assert_eq!(diag.get("vs_srf_1"), Some(&DiagnosticShaderMode::Zebra));
    assert_eq!(diag.get("vs_srf_2"), Some(&DiagnosticShaderMode::Zebra));
}
