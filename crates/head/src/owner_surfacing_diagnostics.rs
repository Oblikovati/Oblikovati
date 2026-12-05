// SPDX-License-Identifier: GPL-2.0-only
//! Live viewport analytical diagnostic shading (`Zebra`, `Isophote`, `GaussianCurvature`,
//! `MeanCurvature`, `DraftAngle`) and 3D `Curvature Comb` quill/envelope overlays for
//! `DesktopOwner::take_scene()` (Wave 5; #4255, #4260, #4261).

use super::{extract_surfacing_patches, push_ribbon_segment};
use oblikovati_model::{
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    history::DocumentSnapshot,
    surfacing::{
        NurbsCurve3D, diagnostics::sample_curve_curvature_comb,
        primary_surfaces::NurbsSurfacePatch,
    },
};
use oblikovati_viewport::{
    ViewportCamera, ViewportDiagnosticShader, ViewportScene, ViewportTriangle,
};

/// Alias-style coral-orange color for 3D curvature comb quills in linear RGBA.
pub const SURFACING_CURVATURE_COMB_QUILL_COLOR: [f32; 4] = [0.98, 0.42, 0.16, 1.0];
/// Bright amber-yellow color for the outer curvature comb envelope polyline in linear RGBA.
pub const SURFACING_CURVATURE_COMB_ENVELOPE_COLOR: [f32; 4] = [1.0, 0.84, 0.18, 1.0];

const CURVE_COMB_SAMPLES: usize = 33;
const PATCH_BOUNDARY_COMB_SAMPLES: usize = 25;

/// Apply active analytical diagnostic shading (`Zebra`, `Isophote`, `GaussianCurvature`,
/// `MeanCurvature`, `DraftAngle`, etc.) directly onto non-exempt surface triangles in `scene`.
pub(crate) fn apply_diagnostic_shading_to_scene(
    scene: &mut ViewportScene,
    shader: &ViewportDiagnosticShader,
    camera: ViewportCamera,
) {
    if scene.triangles.is_empty() {
        return;
    }
    scene.triangles = shader.shade_scene(&scene.triangles, camera);
}

/// Emit 3D curvature comb quills and outer envelope polylines for all unsuppressed authored
/// NURBS curves (`Curve3D`) and surfacing patch boundary isoparms in `snapshot`.
pub(super) fn append_curvature_comb_overlays(
    out: &mut Vec<ViewportTriangle>,
    snapshot: &DocumentSnapshot,
    curvature_scale: f64,
) {
    let scale_mult = if curvature_scale.is_finite() {
        curvature_scale.clamp(0.1, 10.0)
    } else {
        1.0
    };
    for feature in snapshot.work_geometry.features() {
        if feature.suppressed() {
            continue;
        }
        let PartFeatureDefinition::Surfacing(def) = feature.definition() else {
            continue;
        };
        match def.operation() {
            SurfacingOperation::Curve3D { curve, .. } => {
                append_curve_curvature_comb(out, curve, CURVE_COMB_SAMPLES, scale_mult);
            }
            op => {
                for patch in extract_surfacing_patches(op) {
                    append_patch_boundary_curvature_combs(out, &patch, scale_mult);
                }
            }
        }
    }
}

/// Emit 3D curvature comb quills + outer envelope polyline along a single `NurbsCurve3D`.
pub(super) fn append_curve_curvature_comb(
    out: &mut Vec<ViewportTriangle>,
    curve: &NurbsCurve3D,
    sample_count: usize,
    scale_mult: f64,
) {
    let probe = sample_curve_curvature_comb(curve, sample_count, 1.0);
    if !probe.max_curvature.is_finite() || probe.max_curvature <= 1e-9 {
        return;
    }
    let diag = curve_diagonal(&curve.control_points);
    let target_len = (diag * 0.18).clamp(0.15, 2.5);
    let effective_scale = (target_len / probe.max_curvature) * scale_mult;
    let comb = sample_curve_curvature_comb(curve, sample_count, effective_scale);
    let quill_half_w = (diag * 0.0022).clamp(0.006, 0.045);
    let env_half_w = quill_half_w * 1.25;

    for sample in &comb.samples {
        if sample.curvature > 1e-9 {
            push_ribbon_segment(
                out,
                sample.point,
                sample.needle_end,
                quill_half_w,
                SURFACING_CURVATURE_COMB_QUILL_COLOR,
            );
        }
    }
    for pair in comb.samples.windows(2) {
        push_ribbon_segment(
            out,
            pair[0].needle_end,
            pair[1].needle_end,
            env_half_w,
            SURFACING_CURVATURE_COMB_ENVELOPE_COLOR,
        );
    }
}

/// Emit 3D curvature combs along the 4 boundary isoparm curves of `patch` (plus mid-isoparms
/// when boundaries are straight so interior crown/curvature remains visible).
pub(super) fn append_patch_boundary_curvature_combs(
    out: &mut Vec<ViewportTriangle>,
    patch: &NurbsSurfacePatch,
    scale_mult: f64,
) {
    let before = out.len();
    for boundary in extract_patch_boundary_curves(patch) {
        append_curve_curvature_comb(out, &boundary, PATCH_BOUNDARY_COMB_SAMPLES, scale_mult);
    }
    if out.len() == before {
        for mid in extract_patch_mid_isoparm_curves(patch) {
            append_curve_curvature_comb(out, &mid, PATCH_BOUNDARY_COMB_SAMPLES, scale_mult);
        }
    }
}

fn extract_patch_boundary_curves(patch: &NurbsSurfacePatch) -> Vec<NurbsCurve3D> {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    if nu < 2 || nv < 2 {
        return Vec::new();
    }
    let mut curves = Vec::with_capacity(4);
    for iu in [0, nu - 1] {
        let cps = patch.cv_grid[iu].clone();
        let weights = patch.weights.as_ref().map(|w| w[iu].clone());
        if let Ok(curve) = build_boundary_curve(patch.v_degree, patch.v_knots.clone(), cps, weights)
        {
            curves.push(curve);
        }
    }
    for iv in [0, nv - 1] {
        let cps: Vec<[f64; 3]> = (0..nu).map(|iu| patch.cv_grid[iu][iv]).collect();
        let weights = patch
            .weights
            .as_ref()
            .map(|w| (0..nu).map(|iu| w[iu][iv]).collect());
        if let Ok(curve) = build_boundary_curve(patch.u_degree, patch.u_knots.clone(), cps, weights)
        {
            curves.push(curve);
        }
    }
    curves
}

fn extract_patch_mid_isoparm_curves(patch: &NurbsSurfacePatch) -> Vec<NurbsCurve3D> {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let mut curves = Vec::new();
    if nu >= 3 {
        let mid_u = nu / 2;
        let cps = patch.cv_grid[mid_u].clone();
        let weights = patch.weights.as_ref().map(|w| w[mid_u].clone());
        if let Ok(curve) = build_boundary_curve(patch.v_degree, patch.v_knots.clone(), cps, weights)
        {
            curves.push(curve);
        }
    }
    if nv >= 3 {
        let mid_v = nv / 2;
        let cps: Vec<[f64; 3]> = (0..nu).map(|iu| patch.cv_grid[iu][mid_v]).collect();
        let weights = patch
            .weights
            .as_ref()
            .map(|w| (0..nu).map(|iu| w[iu][mid_v]).collect());
        if let Ok(curve) = build_boundary_curve(patch.u_degree, patch.u_knots.clone(), cps, weights)
        {
            curves.push(curve);
        }
    }
    curves
}

fn build_boundary_curve(
    degree: usize,
    knots: Vec<f64>,
    control_points: Vec<[f64; 3]>,
    weights: Option<Vec<f64>>,
) -> Result<NurbsCurve3D, String> {
    NurbsCurve3D::from_explicit(degree, control_points, weights, knots)
}

fn curve_diagonal(pts: &[[f64; 3]]) -> f64 {
    if pts.len() < 2 {
        return 4.0;
    }
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in pts {
        for axis in 0..3 {
            lo[axis] = lo[axis].min(p[axis]);
            hi[axis] = hi[axis].max(p[axis]);
        }
    }
    let dx = hi[0] - lo[0];
    let dy = hi[1] - lo[1];
    let dz = hi[2] - lo[2];
    let diag = (dx * dx + dy * dy + dz * dz).sqrt();
    if diag.is_finite() && diag > 1e-6 {
        diag
    } else {
        4.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
    use oblikovati_automation::dispatch::DispatchWakeup;
    use oblikovati_gui::{
        GuiAdvancedSurfacingAction as Act, GuiDiagnosticShaderMode, GuiSurfacePrimitiveKind,
    };
    use oblikovati_model::identity::{DocumentGuid, GuidSource, IdentityTransitionError};
    use oblikovati_persistence::{
        atomic::{AtomicFiles, StagedFile},
        file_access::DocumentFiles,
        load::PackageFileReader,
    };
    use oblikovati_session::files::FileWorkspace;
    use std::collections::BTreeSet;
    use std::io;
    use std::path::{Path, PathBuf};

    #[derive(Clone, Default)]
    struct FakeFiles;
    struct FakeStage;
    impl PackageFileReader for FakeFiles {
        fn read(&mut self, path: &Path) -> io::Result<Vec<u8>> {
            Err(io::Error::new(io::ErrorKind::NotFound, format!("{path:?}")))
        }
    }
    impl DocumentFiles for FakeFiles {
        fn canonical_path(&mut self, path: &Path) -> io::Result<PathBuf> {
            Ok(path.into())
        }
        fn save_path(&mut self, path: &Path) -> io::Result<PathBuf> {
            Ok(path.into())
        }
    }
    impl StagedFile for FakeStage {
        fn write_contents(&mut self, _: &[u8]) -> io::Result<()> {
            Ok(())
        }
        fn synchronize(&mut self) -> io::Result<()> {
            Ok(())
        }
        fn commit(self, _: &Path) -> io::Result<()> {
            Ok(())
        }
    }
    impl AtomicFiles for FakeFiles {
        type Stage = FakeStage;
        fn stage(&mut self, _: &Path) -> io::Result<FakeStage> {
            Ok(FakeStage)
        }
    }

    struct FakeGuids(u64);
    impl GuidSource for FakeGuids {
        fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
            self.0 += 1;
            Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
                .parse()
                .expect("guid"))
        }
    }

    #[derive(Clone)]
    struct FakeWake;
    impl DispatchWakeup for FakeWake {
        fn wake(&self) -> Result<(), String> {
            Ok(())
        }
    }

    type TestOwner = DesktopOwner<
        DesktopObservations,
        DesktopObservations,
        FakeFiles,
        FakeGuids,
        DesktopObservations,
        FakeWake,
    >;

    fn new_part_owner() -> TestOwner {
        let obs = DesktopObservations::default();
        let ws = FileWorkspace::new(obs.clone(), FakeFiles);
        let mut owner = DesktopOwner::new(
            ws,
            FakeGuids(0),
            obs,
            "test".into(),
            FakeWake,
            DesktopDispatchOptions::default(),
        );
        owner.create_part_document().expect("new part");
        owner
    }

    fn surface_color_signature(scene: &ViewportScene) -> BTreeSet<[u32; 4]> {
        scene
            .triangles
            .iter()
            .filter(|t| t.face_index.is_some() || t.normals.is_some())
            .map(|t| t.color.map(f32::to_bits))
            .collect()
    }

    #[test]
    fn live_diagnostic_modes_produce_distinct_colors_and_restore_standard_shading() {
        let mut owner = new_part_owner();
        owner
            .advanced_surfacing_action(Act::CreateSurfacePrimitiveKind(
                GuiSurfacePrimitiveKind::Sphere,
            ))
            .expect("stage sphere");
        owner
            .advanced_surfacing_action(Act::AcceptSurfacingTool)
            .expect("commit sphere");

        let baseline = owner.take_scene().expect("take scene").expect("scene");
        let base_sig = surface_color_signature(&baseline.scene);
        assert!(
            !base_sig.is_empty(),
            "sphere must emit shaded surface triangles"
        );

        let modes = [
            GuiDiagnosticShaderMode::Zebra,
            GuiDiagnosticShaderMode::Isophote,
            GuiDiagnosticShaderMode::GaussianCurvature,
            GuiDiagnosticShaderMode::MeanCurvature,
            GuiDiagnosticShaderMode::DraftAngle,
        ];
        let mut seen_sigs = Vec::new();
        for mode in modes {
            owner
                .advanced_surfacing_action(Act::SetDiagnosticShader(Some(mode)))
                .expect("enable mode");
            let update = owner
                .take_scene()
                .expect("take scene")
                .expect("invalidated scene after diagnostic mode change");
            let sig = surface_color_signature(&update.scene);
            assert!(
                !sig.is_empty(),
                "{mode:?} must produce non-empty surface triangles"
            );
            assert_ne!(
                sig, base_sig,
                "{mode:?} must differ from standard baseline shading"
            );
            seen_sigs.push((mode, sig));
        }

        // Zebra, Isophote, Curvature, and DraftAngle must produce mutually distinct palettes.
        assert_ne!(seen_sigs[0].1, seen_sigs[1].1, "Zebra vs Isophote");
        assert_ne!(seen_sigs[0].1, seen_sigs[2].1, "Zebra vs GaussianCurvature");
        assert_ne!(seen_sigs[1].1, seen_sigs[4].1, "Isophote vs DraftAngle");
        assert_ne!(
            seen_sigs[2].1, seen_sigs[4].1,
            "GaussianCurvature vs DraftAngle"
        );

        // Toggling diagnostic shading off cleanly restores exact baseline shading.
        owner
            .advanced_surfacing_action(Act::SetDiagnosticShader(None))
            .expect("disable diagnostic shading");
        let restored = owner
            .take_scene()
            .expect("take scene")
            .expect("invalidated scene after clearing shader");
        assert_eq!(surface_color_signature(&restored.scene), base_sig);
    }

    #[test]
    fn curvature_comb_overlay_emits_quills_and_envelope_and_toggles_cleanly_off() {
        let mut owner = new_part_owner();
        // Add a curved 3D CV curve and a curved Sphere surface.
        owner
            .advanced_surfacing_action(Act::CreateCvCurve)
            .expect("cv curve");
        for [x, y, z] in [
            [0.0, 0.0, 0.0],
            [2.0, 3.0, 0.0],
            [5.0, -2.0, 1.0],
            [8.0, 1.0, 0.0],
        ] {
            owner
                .advanced_surfacing_action(Act::AddCurvePointCoordinate {
                    x,
                    y,
                    z,
                    relative: false,
                })
                .expect("add point");
        }
        owner
            .advanced_surfacing_action(Act::AcceptSurfacingTool)
            .expect("commit curve");
        owner
            .advanced_surfacing_action(Act::CreateSurfacePrimitiveKind(
                GuiSurfacePrimitiveKind::Sphere,
            ))
            .expect("stage sphere");
        owner
            .advanced_surfacing_action(Act::AcceptSurfacingTool)
            .expect("commit sphere");

        let off_scene = owner.take_scene().expect("take scene").expect("scene");
        assert!(
            !off_scene
                .scene
                .triangles
                .iter()
                .any(|t| t.color == SURFACING_CURVATURE_COMB_QUILL_COLOR),
            "comb quills must be absent before ToggleCurvatureComb"
        );

        owner
            .advanced_surfacing_action(Act::ToggleCurvatureComb)
            .expect("enable curvature comb");
        assert!(owner.gui_advanced_surfacing_state().show_curvature_comb);
        let on_scene = owner
            .take_scene()
            .expect("take scene")
            .expect("invalidated scene");
        let quill_count = on_scene
            .scene
            .triangles
            .iter()
            .filter(|t| t.color == SURFACING_CURVATURE_COMB_QUILL_COLOR)
            .count();
        let env_count = on_scene
            .scene
            .triangles
            .iter()
            .filter(|t| t.color == SURFACING_CURVATURE_COMB_ENVELOPE_COLOR)
            .count();
        assert!(quill_count > 0, "expected non-empty curvature comb quills");
        assert!(env_count > 0, "expected non-empty curvature comb envelope");

        // Toggling off cleans up all comb geometry.
        owner
            .advanced_surfacing_action(Act::ToggleCurvatureComb)
            .expect("disable curvature comb");
        assert!(!owner.gui_advanced_surfacing_state().show_curvature_comb);
        let cleared = owner
            .take_scene()
            .expect("take scene")
            .expect("invalidated scene");
        assert!(
            !cleared
                .scene
                .triangles
                .iter()
                .any(|t| t.color == SURFACING_CURVATURE_COMB_QUILL_COLOR
                    || t.color == SURFACING_CURVATURE_COMB_ENVELOPE_COLOR)
        );
    }
}
