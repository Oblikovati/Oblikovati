// SPDX-License-Identifier: GPL-2.0-only
//! Shared DesktopOwner, fixture loading, surfacing feature commit, and iso-curvature helpers
//! for M49 Step 8D BDD scenarios (#4253, #4254, #4255, #4261).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_api::wire::OpenDocumentArgs;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::diagnostics::sample_surface_curvature_grid;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::trim_extend::CurveOnSurface2D;
use oblikovati_session::files::FileWorkspace;
use std::path::PathBuf;

#[derive(Clone, Default)]
pub(super) struct EvalTestWake;

impl DispatchWakeup for EvalTestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type EvalOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    EvalTestWake,
>;

pub(super) fn new_part_owner() -> (EvalOwner, MemoryDocumentFiles) {
    let observations = DesktopObservations::default();
    let files = MemoryDocumentFiles::default();
    let workspace = FileWorkspace::new(observations.clone(), files.clone());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        EvalTestWake,
        DesktopDispatchOptions::default(),
    );
    owner
        .create_part_document()
        .expect("create active part document");
    (owner, files)
}

pub(super) fn bdd_root() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("OBK_BDD_ROOT") {
        let p = PathBuf::from(root);
        assert!(p.is_dir(), "OBK_BDD_ROOT does not exist: {}", p.display());
        return Some(p);
    }
    let fallback = PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios");
    fallback.is_dir().then_some(fallback)
}

pub(super) fn resolve_feature_path(rel_feature: &str) -> Option<PathBuf> {
    let root = bdd_root()?;
    let path = root.join(rel_feature);
    if std::env::var_os("OBK_BDD_ROOT").is_some() {
        assert!(
            path.is_file(),
            "OBK_BDD_ROOT is set, but {} does not exist",
            path.display()
        );
    }
    path.is_file().then_some(path)
}

pub(super) struct LoadedFixture {
    pub patches: Vec<NurbsSurfacePatch>,
    pub curves: Vec<NurbsCurve3D>,
    pub bodies: Vec<BrepBodyModel>,
}

/// Load a disposable copy of a native `.opd` fixture into `MemoryDocumentFiles` and open it
/// through `DesktopOwner::open_document_from_gui`, returning all extracted NURBS patches and curves.
pub(super) fn open_disposable_fixture(
    owner: &mut EvalOwner,
    files: &MemoryDocumentFiles,
    rel_fixture_path: &str,
) -> LoadedFixture {
    let root = bdd_root().expect("MCAD-Scenarios root must be available");
    let disk_path = root.join(rel_fixture_path);
    let bytes = std::fs::read(&disk_path)
        .unwrap_or_else(|e| panic!("failed to read fixture {}: {e}", disk_path.display()));
    let virtual_path = PathBuf::from(format!("/disposable/{rel_fixture_path}"));
    files.saved.borrow_mut().insert(virtual_path.clone(), bytes);
    let opened = owner
        .open_document_from_gui(&OpenDocumentArgs {
            full_document_name: virtual_path.to_string_lossy().into_owned(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("open_document_from_gui({rel_fixture_path}) failed: {e}"));
    assert!(opened, "expected {rel_fixture_path} to open cleanly");

    let doc_id = owner
        .documents()
        .workspace()
        .active_document()
        .expect("active document after open");
    let snapshot = owner
        .documents()
        .workspace()
        .session(doc_id)
        .expect("active session")
        .snapshot();

    let mut patches = Vec::new();
    let mut curves = Vec::new();
    let mut bodies = Vec::new();
    for feat in snapshot.work_geometry.features() {
        if let PartFeatureDefinition::NonParametricBase(base) = feat.definition() {
            let body = base.body_definition().clone();
            for face in &body.faces {
                if let Some(bs) = face.surface.bspline.as_ref() {
                    let patch = NurbsSurfacePatch::from_bspline_surface_model(bs)
                        .expect("valid NURBS face in fixture");
                    patches.push(patch);
                }
            }
            for edge in &body.edges {
                if let Some(bs) = edge.curve.bspline.as_ref() {
                    let pts: Vec<[f64; 3]> = bs.poles.iter().map(|p| [p.x, p.y, p.z]).collect();
                    let curve = NurbsCurve3D::from_explicit(
                        bs.degree as usize,
                        pts,
                        bs.weights.clone(),
                        bs.knots.clone(),
                    )
                    .expect("valid NURBS edge curve in fixture");
                    curves.push(curve);
                }
            }
            bodies.push(body);
        }
    }
    assert!(
        !patches.is_empty(),
        "fixture {rel_fixture_path} must contain at least one NURBS surface patch"
    );
    LoadedFixture {
        patches,
        curves,
        bodies,
    }
}

/// Compute max Euclidean surface deviation (in database units `cm`) between two patches
/// over a uniform `grid x grid` normalized parameter sampling.
pub(super) fn max_patch_deviation_cm(
    a: &NurbsSurfacePatch,
    b: &NurbsSurfacePatch,
    grid: usize,
) -> f64 {
    let n = grid.max(2);
    let (ua0, ua1) = a.u_domain();
    let (va0, va1) = a.v_domain();
    let (ub0, ub1) = b.u_domain();
    let (vb0, vb1) = b.v_domain();
    let mut max_d = 0.0_f64;
    for iu in 0..n {
        let su = iu as f64 / (n - 1) as f64;
        for iv in 0..n {
            let sv = iv as f64 / (n - 1) as f64;
            let pa = a.eval(ua0 + su * (ua1 - ua0), va0 + sv * (va1 - va0));
            let pb = b.eval(ub0 + su * (ub1 - ub0), vb0 + sv * (vb1 - vb0));
            let dx = pa[0] - pb[0];
            let dy = pa[1] - pb[1];
            let dz = pa[2] - pb[2];
            let d = (dx * dx + dy * dy + dz * dz).sqrt();
            if d > max_d {
                max_d = d;
            }
        }
    }
    max_d
}

/// Extract iso-Gaussian-curvature `CurveOnSurface2D` segments in UV space using marching squares
/// over `sample_surface_curvature_grid`.
pub(super) fn extract_iso_gaussian_cos(
    patch: &NurbsSurfacePatch,
    target_k: f64,
    grid_n: usize,
) -> Vec<CurveOnSurface2D> {
    let n = grid_n.max(6);
    let grid = sample_surface_curvature_grid(patch, n, n);
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let u_at = |i: usize| u0 + (i as f64 / (n - 1) as f64) * (u1 - u0);
    let v_at = |j: usize| v0 + (j as f64 / (n - 1) as f64) * (v1 - v0);

    let mut segments: Vec<([f64; 2], [f64; 2])> = Vec::new();
    for iu in 0..(n - 1) {
        for iv in 0..(n - 1) {
            let (Some(s00), Some(s10), Some(s11), Some(s01)) = (
                grid[iu][iv],
                grid[iu + 1][iv],
                grid[iu + 1][iv + 1],
                grid[iu][iv + 1],
            ) else {
                continue;
            };
            let vals = [
                s00.gaussian - target_k,
                s10.gaussian - target_k,
                s11.gaussian - target_k,
                s01.gaussian - target_k,
            ];
            let pts = [
                [u_at(iu), v_at(iv)],
                [u_at(iu + 1), v_at(iv)],
                [u_at(iu + 1), v_at(iv + 1)],
                [u_at(iu), v_at(iv + 1)],
            ];
            let mut crossings = Vec::new();
            for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
                if (vals[a] <= 0.0 && vals[b] > 0.0) || (vals[a] > 0.0 && vals[b] <= 0.0) {
                    let denom = vals[b] - vals[a];
                    let t = if denom.abs() > 1e-15 {
                        (-vals[a] / denom).clamp(0.0, 1.0)
                    } else {
                        0.5
                    };
                    crossings.push([
                        pts[a][0] + t * (pts[b][0] - pts[a][0]),
                        pts[a][1] + t * (pts[b][1] - pts[a][1]),
                    ]);
                }
            }
            if crossings.len() == 2 {
                segments.push((crossings[0], crossings[1]));
            }
        }
    }

    segments
        .into_iter()
        .map(|(a, b)| CurveOnSurface2D {
            degree: 1,
            control_points: vec![a, b],
            knots: vec![0.0, 0.0, 1.0, 1.0],
            max_3d_residual: 0.0,
        })
        .collect()
}
