// SPDX-License-Identifier: GPL-2.0-only
//! Shared DesktopOwner, disposable fixture loading, and NURBS geometry helpers
//! for M49 Wave 10-E Transform, Pivot, Symmetry & Deform BDD scenarios
//! (Refs #4249, #4259, #4261).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_api::wire::OpenDocumentArgs;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepSurfaceModel, BsplinePoint3, BsplineSurfaceModel,
};
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::pivot::NurbsBodyInspection;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_session::files::FileWorkspace;
use std::path::PathBuf;

#[derive(Clone, Default)]
pub(super) struct TransformTestWake;

impl DispatchWakeup for TransformTestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type TransformOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    TransformTestWake,
>;

pub(super) fn new_part_owner() -> (TransformOwner, MemoryDocumentFiles) {
    let observations = DesktopObservations::default();
    let files = MemoryDocumentFiles::default();
    let workspace = FileWorkspace::new(observations.clone(), files.clone());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        TransformTestWake,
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

pub(super) fn open_disposable_fixture(
    owner: &mut TransformOwner,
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

/// Build a clamped uniform knot vector for `count` poles and `degree`.
pub(super) fn clamped_uniform_knots(count: usize, degree: usize) -> Vec<f64> {
    let m = count + degree + 1;
    let internal = m - 2 * (degree + 1);
    let mut knots = vec![0.0; degree + 1];
    for i in 1..=internal {
        knots.push(i as f64 / (internal + 1) as f64);
    }
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

/// Build a smooth NURBS surface patch over `[x0..x0+sx] x [y0..y0+sy]` (cm) with `nu x nv` CVs.
pub(super) fn make_grid_patch(
    x0: f64,
    y0: f64,
    sx: f64,
    sy: f64,
    nu: usize,
    nv: usize,
    crown_z: f64,
) -> NurbsSurfacePatch {
    let du = 3.min(nu - 1);
    let dv = 3.min(nv - 1);
    let mut grid = Vec::with_capacity(nu);
    for iu in 0..nu {
        let u = iu as f64 / (nu - 1) as f64;
        let mut row = Vec::with_capacity(nv);
        for iv in 0..nv {
            let v = iv as f64 / (nv - 1) as f64;
            let z = crown_z * (std::f64::consts::PI * u).sin() * (std::f64::consts::PI * v).sin();
            row.push([x0 + u * sx, y0 + v * sy, z]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(
        du,
        dv,
        clamped_uniform_knots(nu, du),
        clamped_uniform_knots(nv, dv),
        grid,
        None,
    )
    .expect("valid grid patch")
}

/// Build a 3D B-Rep box-like body spanning `[0..size_cm]^3` represented as two NURBS faces (top & bottom).
pub(super) fn make_cube_body(size_cm: f64) -> BrepBodyModel {
    let face_at_z = |z: f64| -> BrepFaceModel {
        let poles = vec![
            BsplinePoint3 { x: 0.0, y: 0.0, z },
            BsplinePoint3 {
                x: 0.0,
                y: size_cm,
                z,
            },
            BsplinePoint3 {
                x: size_cm,
                y: 0.0,
                z,
            },
            BsplinePoint3 {
                x: size_cm,
                y: size_cm,
                z,
            },
        ];
        BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(BsplineSurfaceModel {
                    degree_u: 1,
                    degree_v: 1,
                    poles_u: 2,
                    poles_v: 2,
                    poles,
                    weights: None,
                    knots_u: vec![0.0, 0.0, 1.0, 1.0],
                    knots_v: vec![0.0, 0.0, 1.0, 1.0],
                    periodic_u: false,
                    periodic_v: false,
                }),
                ..Default::default()
            },
            ..Default::default()
        }
    };
    BrepBodyModel {
        solid: true,
        faces: vec![face_at_z(0.0), face_at_z(size_cm)],
        ..Default::default()
    }
}

/// Build a cylindrical target surface patch of radius `r_cm` and length `len_cm` along X.
pub(super) fn make_cylindrical_panel(r_cm: f64, len_cm: f64) -> NurbsSurfacePatch {
    let nu = 5;
    let nv = 7;
    let mut grid = Vec::with_capacity(nu);
    for iu in 0..nu {
        let x = (iu as f64 / (nu - 1) as f64) * len_cm;
        let mut row = Vec::with_capacity(nv);
        for iv in 0..nv {
            let theta = -0.6 + 1.2 * (iv as f64 / (nv - 1) as f64);
            row.push([x, r_cm * theta.sin(), r_cm * theta.cos()]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(
        3,
        3,
        clamped_uniform_knots(nu, 3),
        clamped_uniform_knots(nv, 3),
        grid,
        None,
    )
    .expect("valid cylindrical panel")
}

/// Extract pole `(u, v)` from face `face_idx` of a `BrepBodyModel`.
pub(super) fn pole_at(body: &BrepBodyModel, face_idx: usize, u: usize, v: usize) -> [f64; 3] {
    let surf = body.faces[face_idx]
        .surface
        .bspline
        .as_ref()
        .expect("bspline surface");
    let pv = surf.poles_v as usize;
    let p = surf.poles[u * pv + v];
    [p.x, p.y, p.z]
}

/// Bounding box `[min, max]` in cm of all poles/vertices in `body`.
pub(super) fn body_bbox_cm(body: &BrepBodyModel) -> ([f64; 3], [f64; 3]) {
    NurbsBodyInspection::inspect(body)
        .bounding_box
        .expect("non-empty body bbox")
}
