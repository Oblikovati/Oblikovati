// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `diagnostic-shading.feature` (#4255, #4261).

use super::SurfacingEvalWorld;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiDiagnosticShaderMode};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::align_rebuild::{
    align_surface_edge, measure_surface_edge_continuity,
};
use oblikovati_model::surfacing::diagnostics::{
    CurvatureColorConfig, DiagnosticShaderMode, OrientationConfig, ZebraShaderConfig,
    curvature_false_color_rgba, eval_curvature_color_rgba, eval_orientation_rgba, eval_zebra_grid,
    eval_zebra_screen_coord, sample_surface_curvature_grid,
};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::symmetry::SurfaceBoundaryEdge;
use oblikovati_model::surfacing::tool_contract::{ClassAContinuityTolerances, ContinuityOrder};
use oblikovati_viewport::ViewportDiagnosticShader;

const TWO_PATCH_FIXTURE: &str = "fixtures/cad/advanced-surfacing/two-patch-g0-gap.opd";
const NOISY_FIXTURE: &str = "fixtures/cad/advanced-surfacing/noisy-patch.opd";
const VIEW_DIR: [f64; 3] = [1.0, -1.0, 1.0];
const VIEW_UP: [f64; 3] = [0.0, 0.0, 1.0];

#[when("I enable zebra diagnostic shading on P1 and P2")]
fn when_enable_zebra_on_p1_p2(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(TWO_PATCH_FIXTURE);
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetDiagnosticShader(
                Some(GuiDiagnosticShaderMode::Zebra)
            ))
            .expect("enable Zebra diagnostic shader on DesktopOwner")
    );
    let shader = world
        .owner
        .diagnostic_shader()
        .expect("DesktopOwner must publish active ViewportDiagnosticShader");
    assert_eq!(shader.mode, DiagnosticShaderMode::Zebra);
    assert_eq!(
        world
            .owner
            .gui_command_state()
            .expect("gui command state")
            .advanced_surfacing
            .active_diagnostic_shader,
        Some(GuiDiagnosticShaderMode::Zebra)
    );
    world.active_shader = Some(shader);
}

#[then("stripes are displayed on both patches in the viewport")]
fn then_stripes_displayed_on_both_patches(world: &mut SurfacingEvalWorld) {
    let shader = world
        .active_shader
        .expect("active viewport diagnostic shader");
    assert_eq!(shader.mode, DiagnosticShaderMode::Zebra);
    let cfg = ZebraShaderConfig::default();

    for (idx, label) in [(0, "P1"), (1, "P2")] {
        let grid = eval_zebra_grid(&world.patches[idx], 17, 17, VIEW_DIR, &cfg);
        let vals: Vec<f64> = grid.into_iter().flatten().flatten().collect();
        assert!(
            vals.len() >= 200,
            "{label}: expected valid zebra evaluations across patch, got {}",
            vals.len()
        );
        let has_dark = vals.iter().any(|&v| v < 0.5);
        let has_light = vals.iter().any(|&v| v > 0.5);
        assert!(
            has_dark && has_light,
            "{label}: expected both dark and light zebra stripes in viewport"
        );
    }
}

#[then("the stripes break across the shared edge, indicating a tangent discontinuity")]
fn then_stripes_break_across_shared_edge(world: &mut SurfacingEvalWorld) {
    let p1 = &world.patches[0];
    let p2 = &world.patches[1];
    let cfg = ZebraShaderConfig::default();

    let report_before = measure_surface_edge_continuity(
        p1,
        SurfaceBoundaryEdge::UMax,
        p2,
        SurfaceBoundaryEdge::UMin,
        17,
    )
    .expect("measure unaligned continuity");
    assert!(
        report_before.max_tangent_angle_deg > 1.0,
        "expected tangent discontinuity before align, got {:.3} deg",
        report_before.max_tangent_angle_deg
    );

    let mut max_stripe_jump = 0.0_f64;
    for i in 1..16 {
        let v = i as f64 / 16.0;
        let n1 = p1.normal(1.0, v).expect("P1 edge normal");
        let n2 = p2.normal(0.0, v).expect("P2 edge normal");
        let s1 = eval_zebra_screen_coord(n1, VIEW_DIR, VIEW_UP, &cfg).expect("P1 zebra coord");
        let s2 = eval_zebra_screen_coord(n2, VIEW_DIR, VIEW_UP, &cfg).expect("P2 zebra coord");
        max_stripe_jump = max_stripe_jump.max((s1 - s2).abs());
    }
    assert!(
        max_stripe_jump > 0.05,
        "expected visible zebra stripe break across unaligned edge, got jump {max_stripe_jump:.4}"
    );
    world.zebra_edge_jump_before = max_stripe_jump;
}

#[then("after aligning P2 to P1 at G2 the stripes pass the edge without a break or kink")]
fn then_after_align_g2_stripes_pass_without_break_or_kink(world: &mut SurfacingEvalWorld) {
    let p1 = &world.patches[0];
    let p2 = &world.patches[1];
    let cfg = ZebraShaderConfig::default();

    let aligned_p2 = align_surface_edge(
        p1,
        SurfaceBoundaryEdge::UMax,
        p2,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G2Curvature,
    )
    .expect("align P2 to P1 at G2");

    let report_after = measure_surface_edge_continuity(
        p1,
        SurfaceBoundaryEdge::UMax,
        &aligned_p2,
        SurfaceBoundaryEdge::UMin,
        17,
    )
    .expect("measure G2 aligned continuity");
    assert!(
        report_after.meets(
            ContinuityOrder::G2Curvature,
            ClassAContinuityTolerances::default()
        ),
        "expected G2 continuity after align, got {report_after:?}"
    );

    // No break: zebra screen-space coordinate matches across the shared edge (< 1e-4).
    let mut max_jump_after = 0.0_f64;
    for i in 1..16 {
        let v = i as f64 / 16.0;
        let n1 = p1.normal(1.0, v).expect("P1 edge normal");
        let n2 = aligned_p2.normal(0.0, v).expect("aligned P2 edge normal");
        let s1 = eval_zebra_screen_coord(n1, VIEW_DIR, VIEW_UP, &cfg).expect("P1 zebra");
        let s2 = eval_zebra_screen_coord(n2, VIEW_DIR, VIEW_UP, &cfg).expect("P2 zebra");
        max_jump_after = max_jump_after.max((s1 - s2).abs());
    }
    assert!(
        max_jump_after < 1e-4,
        "expected zero zebra break after G2 align, got jump {max_jump_after:.3e} (was {:.3e})",
        world.zebra_edge_jump_before
    );
}

#[given("diagnostic shading is set to a Gaussian curvature map with a chosen range")]
fn given_gaussian_curvature_map_with_range(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(NOISY_FIXTURE);
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetDiagnosticShader(
                Some(GuiDiagnosticShaderMode::GaussianCurvature)
            ))
            .expect("set GaussianCurvature shader")
    );
    let shader = world
        .owner
        .diagnostic_shader()
        .expect("active GaussianCurvature shader");
    assert_eq!(shader.mode, DiagnosticShaderMode::GaussianCurvature);
    assert_eq!(
        shader.mode,
        ViewportDiagnosticShader::from_mode(DiagnosticShaderMode::GaussianCurvature).mode
    );
    world.active_shader = Some(shader);
    world.curvature_map_range = Some((-0.05, 0.05));
}

#[then("each surface point is coloured by its curvature value within that range")]
fn then_each_point_coloured_by_curvature(world: &mut SurfacingEvalWorld) {
    let (k_min, k_max) = world.curvature_map_range.expect("curvature range");
    let patch = &world.patches[0];
    let grid = sample_surface_curvature_grid(patch, 9, 9);
    let cfg = CurvatureColorConfig::default();

    let mut colors = Vec::new();
    for sample in grid.into_iter().flatten().flatten() {
        let range_rgba = curvature_false_color_rgba(sample.gaussian, k_min, k_max);
        let calibrated_rgba = eval_curvature_color_rgba(sample.gaussian, true, &cfg);
        for rgba in [range_rgba, calibrated_rgba] {
            assert!(
                rgba.iter()
                    .all(|c| c.is_finite() && (0.0..=1.0).contains(c)),
                "invalid RGBA colour {rgba:?}"
            );
            assert!((rgba[3] - 1.0).abs() < 1e-6, "expected opaque alpha");
        }
        colors.push(range_rgba);
    }
    assert!(colors.len() >= 64, "expected full grid of coloured points");
    let first = colors[0];
    let varies = colors.iter().any(|c| {
        (c[0] - first[0]).abs() + (c[1] - first[1]).abs() + (c[2] - first[2]).abs() > 0.05
    });
    assert!(
        varies,
        "expected curvature map colours to vary across curved surface"
    );
    world.curvature_map_colors = colors;
}

#[then("a legend maps colours to curvature values")]
fn then_legend_maps_colours_to_curvature_values(world: &mut SurfacingEvalWorld) {
    let (k_min, k_max) = world.curvature_map_range.expect("curvature range");
    let k_mid = 0.5 * (k_min + k_max);

    let c_min = curvature_false_color_rgba(k_min, k_min, k_max);
    let c_mid = curvature_false_color_rgba(k_mid, k_min, k_max);
    let c_max = curvature_false_color_rgba(k_max, k_min, k_max);

    // Legend spans Blue (min) -> Green (mid) -> Red (max).
    assert!(
        c_min[2] > 0.9 && c_min[0] < 0.1,
        "min stop should be blue: {c_min:?}"
    );
    assert!(
        c_mid[1] > 0.9 && c_mid[0] < 0.1,
        "mid stop should be green: {c_mid:?}"
    );
    assert!(
        c_max[0] > 0.9 && c_max[2] < 0.1,
        "max stop should be red: {c_max:?}"
    );
}

#[given("a surface with flipped normals")]
fn given_surface_with_flipped_normals(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(TWO_PATCH_FIXTURE);
    let p1 = &world.patches[0];
    // Reverse U CV order to flip surface normal (du x dv points -Z, away from +Z camera).
    let flipped_grid: Vec<Vec<[f64; 3]>> = p1.cv_grid.iter().rev().cloned().collect();
    let flipped = NurbsSurfacePatch::new(
        p1.u_degree,
        p1.v_degree,
        p1.u_knots.clone(),
        p1.v_knots.clone(),
        flipped_grid,
        p1.weights.clone(),
    )
    .expect("construct flipped-normal patch");
    let n = flipped.normal(0.5, 0.5).expect("flipped normal");
    assert!(
        n[2] < 0.0,
        "expected flipped normal to face away from +Z camera, got {n:?}"
    );
    world.flipped_patch = Some(flipped);
}

#[when("I shade by Orientation")]
fn when_shade_by_orientation(world: &mut SurfacingEvalWorld) {
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetDiagnosticShader(
                Some(GuiDiagnosticShaderMode::Orientation)
            ))
            .expect("activate Orientation diagnostic shader")
    );
    let shader = world
        .owner
        .diagnostic_shader()
        .expect("active Orientation shader");
    assert_eq!(shader.mode, DiagnosticShaderMode::Orientation);

    let flipped = world.flipped_patch.as_ref().expect("flipped surface");
    let normal = flipped.normal(0.5, 0.5).expect("flipped surface normal");
    let rgba = eval_orientation_rgba(normal, VIEW_DIR, &OrientationConfig::default())
        .expect("evaluate orientation colour");
    world.active_shader = Some(shader);
    world.orientation_sample_rgba = Some(rgba);
}

#[then("its visible side is red")]
fn then_visible_side_is_red(world: &mut SurfacingEvalWorld) {
    let rgba = world
        .orientation_sample_rgba
        .expect("orientation RGBA sample");
    let back_red = OrientationConfig::default().back_color;
    assert_eq!(
        rgba, back_red,
        "expected back-facing red orientation colour"
    );
    assert!(
        rgba[0] > 0.8 && rgba[1] < 0.3 && rgba[2] < 0.3,
        "expected red RGBA, got {rgba:?}"
    );
}
