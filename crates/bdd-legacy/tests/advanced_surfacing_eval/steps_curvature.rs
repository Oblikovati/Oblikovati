// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `curvature-evaluation.feature` (#4255, #4261).

use super::SurfacingEvalWorld;
use super::harness::extract_iso_gaussian_cos;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiDiagnosticShaderMode};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::surfacing_feature::{
    SurfacingFeatureDefinition, SurfacingOperation,
};
use oblikovati_model::surfacing::diagnostics::{
    DiagnosticShaderMode, eval_surface_curvature, sample_surface_curvature_grid,
};

const NOISY_FIXTURE: &str = "fixtures/cad/advanced-surfacing/noisy-patch.opd";

#[given("Curvature evaluation is active with Curvature Type Gaussian")]
fn given_curvature_eval_gaussian(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(NOISY_FIXTURE);
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetDiagnosticShader(
                Some(GuiDiagnosticShaderMode::GaussianCurvature)
            ))
            .expect("activate Gaussian curvature evaluation")
    );
    let shader = world
        .owner
        .diagnostic_shader()
        .expect("active GaussianCurvature shader");
    assert_eq!(shader.mode, DiagnosticShaderMode::GaussianCurvature);
    world.active_shader = Some(shader);
}

#[when("I enter a curvature value and select the surface")]
fn when_enter_curvature_value_and_select_surface(world: &mut SurfacingEvalWorld) {
    let patch = &world.patches[0];
    let grid = sample_surface_curvature_grid(patch, 15, 15);
    let mut k_min = f64::INFINITY;
    let mut k_max = f64::NEG_INFINITY;
    for s in grid.into_iter().flatten().flatten() {
        k_min = k_min.min(s.gaussian);
        k_max = k_max.max(s.gaussian);
    }
    assert!(
        k_min.is_finite() && k_max.is_finite() && (k_max - k_min) > 1e-6,
        "noisy-patch.opd must have non-constant Gaussian curvature range [{k_min}, {k_max}]"
    );
    // Choose a target Gaussian curvature value strictly inside the surface's range.
    let target_k = 0.5 * (k_min + k_max);
    let cos_list = extract_iso_gaussian_cos(patch, target_k, 25);

    world.iso_target_gaussian = Some(target_k);
    world.iso_cos_curves = cos_list;
}

#[then("curves-on-surface are created along lines of that constant Gaussian curvature")]
fn then_cos_created_along_iso_gaussian(world: &mut SurfacingEvalWorld) {
    let patch = &world.patches[0];
    let target_k = world
        .iso_target_gaussian
        .expect("target Gaussian curvature value");
    assert!(
        !world.iso_cos_curves.is_empty(),
        "expected at least one iso-Gaussian curve-on-surface to be created"
    );

    // Attach all extracted iso-curvature COS to the surface's B-Rep face and verify curvature
    // along each COS matches `target_k`.
    let mut body = patch.to_brep_body_model();
    for cos in &world.iso_cos_curves {
        cos.attach_to_face(&mut body.faces[0]);
        let [u, v] = cos.eval(0.5);
        let sample = eval_surface_curvature(patch, u, v).expect("evaluate curvature on iso-COS");
        assert!(
            (sample.gaussian - target_k).abs() < 5e-2,
            "iso-COS midpoint Gaussian curvature {:.5} diverged from target {:.5}",
            sample.gaussian,
            target_k
        );
    }
    assert_eq!(
        body.faces[0].curves_on_surface.len(),
        world.iso_cos_curves.len()
    );
}

#[given("a sphere of radius 10 mm")]
fn given_sphere_radius_10mm(world: &mut SurfacingEvalWorld) {
    // 10 mm = 1.0 cm in Oblikovati database units.
    let op = SurfacingOperation::PrimitiveSphere {
        center: [0.0, 0.0, 0.0],
        radius: 1.0,
        degree: None,
        spans: None,
        sweep: None,
    };
    let def = SurfacingFeatureDefinition::new(op.clone())
        .expect("valid PrimitiveSphere feature definition");
    assert_eq!(def.operation().default_feature_prefix(), "SurfacePrimitive");
    let sphere = op.build_patch().expect("build NURBS sphere patch");
    world.sphere_patch = Some(sphere);
}

#[when("I evaluate Gaussian curvature")]
fn when_evaluate_gaussian_curvature(world: &mut SurfacingEvalWorld) {
    let sphere = world.sphere_patch.as_ref().expect("sphere patch");
    let mut values_mm2 = Vec::new();
    // Sample across interior non-polar (u, v) stations; convert cm^-2 -> mm^-2 by dividing by 100.
    for &u in &[0.12, 0.27, 0.43, 0.61, 0.78, 0.91] {
        for &v in &[0.2, 0.35, 0.5, 0.65, 0.8] {
            let sample = eval_surface_curvature(sphere, u, v).expect("non-polar sphere curvature");
            values_mm2.push(sample.gaussian / 100.0);
        }
    }
    assert!(!values_mm2.is_empty());
    world.sphere_gaussian_mm2 = values_mm2;
}

#[then("it reads 0.01 per square millimetre everywhere")]
fn then_reads_001_per_sq_mm_everywhere(world: &mut SurfacingEvalWorld) {
    assert!(
        world.sphere_gaussian_mm2.len() >= 25,
        "expected comprehensive sphere curvature sampling"
    );
    for (idx, &k_mm2) in world.sphere_gaussian_mm2.iter().enumerate() {
        assert!(
            (k_mm2 - 0.01).abs() < 1e-6,
            "sample {idx}: expected Gaussian curvature 0.01 mm^-2, got {k_mm2:.9}"
        );
    }
}
