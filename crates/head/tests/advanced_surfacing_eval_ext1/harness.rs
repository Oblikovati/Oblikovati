// SPDX-License-Identifier: GPL-2.0-only
//! Shared DesktopOwner, fixture loading, and geometry helpers for M49 Wave 11-A
//! (`advanced_surfacing_eval_ext1` — Refs #4255, #4256, #4259, #4261).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_api::wire::OpenDocumentArgs;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::mesh::TriangleMesh;
use oblikovati_model::surfacing::primary_surfaces::{NurbsSurfacePatch, primitive_plane};
use oblikovati_session::files::FileWorkspace;
use std::path::PathBuf;

#[derive(Clone, Default)]
pub(super) struct Ext1TestWake;

impl DispatchWakeup for Ext1TestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type Ext1Owner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    Ext1TestWake,
>;

pub(super) fn new_part_owner() -> (Ext1Owner, MemoryDocumentFiles) {
    let observations = DesktopObservations::default();
    let files = MemoryDocumentFiles::default();
    let workspace = FileWorkspace::new(observations.clone(), files.clone());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        Ext1TestWake,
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
    pub meshes: Vec<TriangleMesh>,
}

pub(super) fn open_disposable_fixture(
    owner: &mut Ext1Owner,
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

    let mut meshes = Vec::new();
    if rel_fixture_path.ends_with("patch-and-scan.opd") {
        let obj_path = root.join("fixtures/cad/advanced-surfacing/patch-and-scan-scan.obj");
        if obj_path.is_file() {
            let obj_text = std::fs::read_to_string(&obj_path)
                .unwrap_or_else(|e| panic!("failed to read {}: {e}", obj_path.display()));
            let mesh = TriangleMesh::from_obj_str(&obj_text)
                .expect("valid OBJ scan mesh for patch-and-scan");
            meshes.push(mesh);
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
        meshes,
    }
}

/// Build a clamped uniform knot vector for `n_cvs` control points and `degree`.
fn clamped_uniform_knots(n_cvs: usize, degree: usize) -> Vec<f64> {
    let m = n_cvs + degree + 1;
    let interior = m - 2 * (degree + 1);
    let mut knots = vec![0.0; degree + 1];
    knots.reserve(interior + degree + 1);
    for i in 1..=interior {
        knots.push(i as f64 / (interior + 1) as f64);
    }
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

/// Build an unweighted `NurbsSurfacePatch` from a control-point grid with clamped uniform knots.
pub(super) fn make_unweighted_patch(
    u_degree: usize,
    v_degree: usize,
    cv_grid: Vec<Vec<[f64; 3]>>,
) -> NurbsSurfacePatch {
    let nu = cv_grid.len();
    let nv = cv_grid[0].len();
    let u_knots = clamped_uniform_knots(nu, u_degree);
    let v_knots = clamped_uniform_knots(nv, v_degree);
    NurbsSurfacePatch::new(u_degree, v_degree, u_knots, v_knots, cv_grid, None)
        .expect("valid unweighted NURBS patch")
}

/// Build a flat planar NURBS patch on z = 0 spanning `[0, width] x [0, height]` (in mm or cm).
pub(super) fn make_planar_patch(width: f64, height: f64) -> NurbsSurfacePatch {
    primitive_plane(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        width,
        height,
    )
    .expect("valid planar patch")
}

/// Build two patches meeting along `x = 0` at a crease angle of `crease_deg` degrees.
pub(super) fn make_creased_patch_pair(crease_deg: f64) -> (NurbsSurfacePatch, NurbsSurfacePatch) {
    let rad = crease_deg.to_radians();
    let dx = rad.cos();
    let dz = rad.sin();
    let len = 10.0;
    let width = 10.0;
    let mut grid_a = Vec::new();
    let mut grid_b = Vec::new();
    for iu in 0..4 {
        let su = iu as f64 / 3.0;
        let mut row_a = Vec::new();
        let mut row_b = Vec::new();
        for iv in 0..4 {
            let sv = iv as f64 / 3.0;
            let y = sv * width;
            // Patch A: x in [-len, 0], z = 0
            row_a.push([-len * (1.0 - su), y, 0.0]);
            // Patch B: x in [0, len*cos(rad)], z = len*sin(rad)
            row_b.push([len * su * dx, y, len * su * dz]);
        }
        grid_a.push(row_a);
        grid_b.push(row_b);
    }
    let pa = make_unweighted_patch(3, 3, grid_a);
    let pb = make_unweighted_patch(3, 3, grid_b);
    (pa, pb)
}

/// Build two planar patches separated by a linearly varying gap from `min_gap` to `max_gap` along Y.
pub(super) fn make_gapped_patch_pair(
    min_gap: f64,
    max_gap: f64,
) -> (NurbsSurfacePatch, NurbsSurfacePatch) {
    let len = 10.0;
    let width = 10.0;
    let mut grid_a = Vec::new();
    let mut grid_b = Vec::new();
    for iu in 0..4 {
        let su = iu as f64 / 3.0;
        let mut row_a = Vec::new();
        let mut row_b = Vec::new();
        for iv in 0..4 {
            let sv = iv as f64 / 3.0;
            let y = sv * width;
            let gap = min_gap + sv * (max_gap - min_gap);
            row_a.push([-len * (1.0 - su), y, 0.0]);
            row_b.push([gap + len * su, y, 0.0]);
        }
        grid_a.push(row_a);
        grid_b.push(row_b);
    }
    let pa = make_unweighted_patch(3, 3, grid_a);
    let pb = make_unweighted_patch(3, 3, grid_b);
    (pa, pb)
}

/// Build a bicubic patch with a smooth curved profile (positive curvature along U and V).
pub(super) fn make_curved_patch(width: f64, height: f64, crown: f64) -> NurbsSurfacePatch {
    let mut grid = Vec::new();
    for iu in 0..4 {
        let su = iu as f64 / 3.0;
        let mut row = Vec::new();
        for iv in 0..4 {
            let sv = iv as f64 / 3.0;
            let bump =
                crown * (su * std::f64::consts::PI).sin() * (sv * std::f64::consts::PI).sin();
            row.push([su * width, sv * height, bump]);
        }
        grid.push(row);
    }
    make_unweighted_patch(3, 3, grid)
}

/// Translate every control point of a `NurbsSurfacePatch` by `delta`.
pub(super) fn translate_patch(patch: &NurbsSurfacePatch, delta: [f64; 3]) -> NurbsSurfacePatch {
    let grid: Vec<Vec<[f64; 3]>> = patch
        .cv_grid
        .iter()
        .map(|row| {
            row.iter()
                .map(|p| [p[0] + delta[0], p[1] + delta[1], p[2] + delta[2]])
                .collect()
        })
        .collect();
    NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        grid,
        patch.weights.clone(),
    )
    .expect("translated patch")
}
