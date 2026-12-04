// SPDX-License-Identifier: GPL-2.0-only
//! Shared DesktopOwner, disposable fixture loading, and viewport tessellation helpers
//! for M49 Step 9C Locators / Deviation / Deform / Studio BDD scenarios (#4256, #4259, #4260, #4261).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_api::wire::OpenDocumentArgs;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_session::files::FileWorkspace;
use oblikovati_viewport::{ViewportScene, ViewportTriangle};
use std::path::PathBuf;

#[derive(Clone, Default)]
pub(super) struct StudioTestWake;

impl DispatchWakeup for StudioTestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type StudioOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    StudioTestWake,
>;

pub(super) fn new_part_owner() -> (StudioOwner, MemoryDocumentFiles) {
    let observations = DesktopObservations::default();
    let files = MemoryDocumentFiles::default();
    let workspace = FileWorkspace::new(observations.clone(), files.clone());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        StudioTestWake,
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
    owner: &mut StudioOwner,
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

/// Compute axis-aligned bounding box `[min, max]` (in cm) of a `NurbsSurfacePatch` via UV sampling.
pub(super) fn patch_bbox_cm(patch: &NurbsSurfacePatch, grid: usize) -> ([f64; 3], [f64; 3]) {
    let n = grid.max(4);
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for iu in 0..n {
        let u = u0 + (iu as f64 / (n - 1) as f64) * (u1 - u0);
        for iv in 0..n {
            let v = v0 + (iv as f64 / (n - 1) as f64) * (v1 - v0);
            let p = patch.eval(u, v);
            for a in 0..3 {
                min[a] = min[a].min(p[a]);
                max[a] = max[a].max(p[a]);
            }
        }
    }
    (min, max)
}

/// Tessellate a `NurbsSurfacePatch` on a `grid x grid` UV mesh into a `ViewportScene`.
pub(super) fn tessellate_patch_to_scene(patch: &NurbsSurfacePatch, grid: usize) -> ViewportScene {
    let n = grid.max(4);
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let mut pts = vec![vec![[0.0f32; 3]; n]; n];
    for (iu, row) in pts.iter_mut().enumerate() {
        let u = u0 + (iu as f64 / (n - 1) as f64) * (u1 - u0);
        for (iv, slot) in row.iter_mut().enumerate() {
            let v = v0 + (iv as f64 / (n - 1) as f64) * (v1 - v0);
            let p = patch.eval(u, v);
            *slot = [p[0] as f32, p[1] as f32, p[2] as f32];
        }
    }
    let mut triangles = Vec::with_capacity(2 * (n - 1) * (n - 1));
    let color = [0.72, 0.76, 0.82, 1.0];
    for iu in 0..(n - 1) {
        for iv in 0..(n - 1) {
            let p00 = pts[iu][iv];
            let p10 = pts[iu + 1][iv];
            let p11 = pts[iu + 1][iv + 1];
            let p01 = pts[iu][iv + 1];
            triangles.push(ViewportTriangle {
                positions: [p00, p10, p11],
                normals: None,
                color,
                face_index: Some(0),
            });
            triangles.push(ViewportTriangle {
                positions: [p00, p11, p01],
                normals: None,
                color,
                face_index: Some(0),
            });
        }
    }
    ViewportScene {
        background: [0.15, 0.16, 0.18],
        triangles,
    }
}

/// Construct a smooth bicubic NURBS patch over `[0..10] x [0..10]` cm with gentle crown.
pub(super) fn default_bicubic_patch() -> NurbsSurfacePatch {
    let mut grid = Vec::with_capacity(4);
    for iu in 0..4 {
        let mut row = Vec::with_capacity(4);
        for iv in 0..4 {
            let x = (iu as f64) * (10.0 / 3.0);
            let y = (iv as f64) * (10.0 / 3.0);
            let z = if (1..=2).contains(&iu) && (1..=2).contains(&iv) {
                0.8
            } else {
                0.0
            };
            row.push([x, y, z]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(
        3,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("valid bicubic patch")
}
