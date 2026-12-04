// SPDX-License-Identifier: GPL-2.0-only
//! Shared DesktopOwner, geometry builders, mesh/NURBS helpers, and vector/image serializers
//! for M49 Wave 11-E Workspace Menu (Part 1) BDD scenarios (Refs #4260, #4261).

use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_api::wire::OpenDocumentArgs;
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_head::{DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadWork};
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::mesh::TriangleMesh;
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::symmetry::SymmetryPlane;
use oblikovati_session::files::FileWorkspace;
use std::path::PathBuf;

#[derive(Clone, Default)]
pub(super) struct Ws1TestWake;

impl DispatchWakeup for Ws1TestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

pub(super) type Ws1Owner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    Ws1TestWake,
>;

pub(super) fn new_part_owner() -> (Ws1Owner, MemoryDocumentFiles) {
    let observations = DesktopObservations::default();
    let files = MemoryDocumentFiles::default();
    let workspace = FileWorkspace::new(observations.clone(), files.clone());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        Ws1TestWake,
        DesktopDispatchOptions::default(),
    );
    owner
        .create_part_document()
        .expect("create active part document");
    (owner, files)
}

pub(super) fn resolve_feature_path(rel_feature: &str) -> Option<PathBuf> {
    crate::advanced_surfacing_bdd_root::resolve_bdd_feature(rel_feature)
}

/// Load the real `half-hood.opd` fixture surface via `DesktopOwner` when available (and fail-closed
/// under `OBK_BDD_STRICT=1`), falling back to a synthetic `+Y` patch only in non-strict mode
/// without a scenarios checkout.
pub(super) fn load_half_hood_patch(
    owner: &mut Ws1Owner,
    files: &MemoryDocumentFiles,
) -> NurbsSurfacePatch {
    const REL: &str = "fixtures/cad/advanced-surfacing/half-hood.opd";
    let Some(disk_path) = crate::advanced_surfacing_bdd_root::resolve_bdd_feature(REL) else {
        return make_patch_at([0.0, 2.0, 0.0]);
    };
    let bytes = std::fs::read(&disk_path)
        .unwrap_or_else(|e| panic!("failed to read fixture {}: {e}", disk_path.display()));
    let virtual_path = PathBuf::from(format!("/disposable/{REL}"));
    files.saved.borrow_mut().insert(virtual_path.clone(), bytes);
    let opened = owner
        .open_document_from_gui(&OpenDocumentArgs {
            full_document_name: virtual_path.to_string_lossy().into_owned(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("open_document_from_gui({REL}) failed: {e}"));
    assert!(opened, "expected {REL} to open cleanly");
    let doc_id = owner
        .documents()
        .workspace()
        .active_document()
        .expect("active document after opening half-hood.opd");
    let snap = owner
        .documents()
        .workspace()
        .session(doc_id)
        .expect("active session")
        .snapshot();
    for feat in snap.work_geometry.features() {
        match feat.definition() {
            PartFeatureDefinition::NonParametricBase(base) => {
                for face in &base.body_definition().faces {
                    if let Some(bs) = face.surface.bspline.as_ref() {
                        let patch = NurbsSurfacePatch::from_bspline_surface_model(bs)
                            .expect("valid NURBS face in half-hood.opd");
                        return if patch.eval(0.5, 0.5)[1] < 0.0 {
                            mirror_patch_xz(&patch, false)
                        } else {
                            patch
                        };
                    }
                }
            }
            PartFeatureDefinition::Surfacing(def) => {
                if let Ok(patch) = def.operation().build_patch() {
                    return if patch.eval(0.5, 0.5)[1] < 0.0 {
                        mirror_patch_xz(&patch, false)
                    } else {
                        patch
                    };
                }
            }
            _ => {}
        }
    }
    panic!("fixture {REL} must contain a NURBS surface patch");
}

/// Build a smooth bicubic NURBS patch shifted by `offset_cm` (in cm; 10 mm = 1 cm).
pub(super) fn make_patch_at(offset_cm: [f64; 3]) -> NurbsSurfacePatch {
    let mut grid = Vec::with_capacity(4);
    for iu in 0..4 {
        let mut row = Vec::with_capacity(4);
        for iv in 0..4 {
            let x = offset_cm[0] + (iu as f64) * 1.0;
            let y = offset_cm[1] + (iv as f64) * 1.0;
            let z = offset_cm[2]
                + if (1..=2).contains(&iu) && (1..=2).contains(&iv) {
                    0.25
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

/// Build a planar patch in the XZ plane at `y_cm` with surface normal facing `+Y`.
pub(super) fn make_xz_facing_pos_y_patch(y_cm: f64) -> NurbsSurfacePatch {
    // dP/du = (+X), dP/dv = (-Z) => (dP/du) x (dP/dv) = (1,0,0) x (0,0,-1) = (0, +1, 0) (+Y).
    let mut grid = Vec::with_capacity(4);
    for iu in 0..4 {
        let mut row = Vec::with_capacity(4);
        for iv in 0..4 {
            let x = (iu as f64) * 1.0;
            let z = -(iv as f64) * 1.0;
            row.push([x, y_cm, z]);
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
    .expect("valid XZ patch")
}

/// Build a NURBS curve of given `degree` shifted by `offset_cm`.
pub(super) fn make_curve_at(offset_cm: [f64; 3], degree: usize) -> NurbsCurve3D {
    let n = degree + 1;
    let mut cvs = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f64 / (n - 1).max(1) as f64;
        let x = offset_cm[0] + t * 5.0;
        let y = offset_cm[1] + (t * std::f64::consts::PI).sin() * 1.2;
        let z = offset_cm[2] + (t * 2.0 * std::f64::consts::PI).sin() * 0.25;
        cvs.push([x, y, z]);
    }
    NurbsCurve3D::from_cvs(degree, cvs, None).expect("valid NURBS curve")
}

/// Build a ruled/skinned NURBS patch between two curves.
pub(super) fn make_skin_patch(c0: &NurbsCurve3D, c1: &NurbsCurve3D) -> NurbsSurfacePatch {
    let mut grid = Vec::with_capacity(4);
    for iu in 0..4 {
        let u = iu as f64 / 3.0;
        let p0 = c0.eval(u);
        let p1 = c1.eval(u);
        let mut row = Vec::with_capacity(4);
        for iv in 0..4 {
            let v = iv as f64 / 3.0;
            row.push([
                p0[0] * (1.0 - v) + p1[0] * v,
                p0[1] * (1.0 - v) + p1[1] * v,
                p0[2] * (1.0 - v) + p1[2] * v,
            ]);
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
    .expect("valid skinned patch")
}

/// Translate every CV of a `NurbsSurfacePatch` by `delta_cm`.
pub(super) fn translate_patch(patch: &NurbsSurfacePatch, delta_cm: [f64; 3]) -> NurbsSurfacePatch {
    let grid: Vec<Vec<[f64; 3]>> = patch
        .cv_grid
        .iter()
        .map(|row| {
            row.iter()
                .map(|p| [p[0] + delta_cm[0], p[1] + delta_cm[1], p[2] + delta_cm[2]])
                .collect()
        })
        .collect();
    NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        grid,
        None,
    )
    .expect("translated patch")
}

/// Translate every CV of a `NurbsCurve3D` by `delta_cm`.
pub(super) fn translate_curve(curve: &NurbsCurve3D, delta_cm: [f64; 3]) -> NurbsCurve3D {
    let cvs: Vec<[f64; 3]> = curve
        .control_points
        .iter()
        .map(|p| [p[0] + delta_cm[0], p[1] + delta_cm[1], p[2] + delta_cm[2]])
        .collect();
    NurbsCurve3D::from_cvs(curve.degree, cvs, None).expect("translated curve")
}

/// Mirror a `NurbsSurfacePatch` across the world XZ plane (`y -> -y`).
/// When `keep_normals` is true, reverse the U CV ordering so the outward normal orientation is
/// preserved (facing `-Y` outward when the original faced `+Y` outward).
pub(super) fn mirror_patch_xz(patch: &NurbsSurfacePatch, keep_normals: bool) -> NurbsSurfacePatch {
    let plane = SymmetryPlane::world_xz();
    let mut grid: Vec<Vec<[f64; 3]>> = patch
        .cv_grid
        .iter()
        .map(|row| row.iter().map(|&p| plane.mirror_point(p)).collect())
        .collect();
    if keep_normals {
        grid.reverse();
    }
    NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        patch.u_knots.clone(),
        patch.v_knots.clone(),
        grid,
        None,
    )
    .expect("mirrored patch")
}

/// Evaluate unit surface normal at `(u, v)`.
pub(super) fn patch_normal_at(patch: &NurbsSurfacePatch, u: f64, v: f64) -> [f64; 3] {
    let eps = 1e-4;
    let p_u0 = patch.eval((u - eps).max(0.0), v);
    let p_u1 = patch.eval((u + eps).min(1.0), v);
    let p_v0 = patch.eval(u, (v - eps).max(0.0));
    let p_v1 = patch.eval(u, (v + eps).min(1.0));
    let du = [p_u1[0] - p_u0[0], p_u1[1] - p_u0[1], p_u1[2] - p_u0[2]];
    let dv = [p_v1[0] - p_v0[0], p_v1[1] - p_v0[1], p_v1[2] - p_v0[2]];
    let n = [
        du[1] * dv[2] - du[2] * dv[1],
        du[2] * dv[0] - du[0] * dv[2],
        du[0] * dv[1] - du[1] * dv[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
    [n[0] / len, n[1] / len, n[2] / len]
}

/// Build a closed watertight axis-aligned box `TriangleMesh` of height `height_mm` along Z.
pub(super) fn make_closed_box_mesh(height_mm: f64) -> TriangleMesh {
    let verts = vec![
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [10.0, 10.0, 0.0],
        [0.0, 10.0, 0.0],
        [0.0, 0.0, height_mm],
        [10.0, 0.0, height_mm],
        [10.0, 10.0, height_mm],
        [0.0, 10.0, height_mm],
    ];
    let tris = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [1, 2, 6],
        [1, 6, 5],
        [2, 3, 7],
        [2, 7, 6],
        [3, 0, 4],
        [3, 4, 7],
    ];
    TriangleMesh::new(verts, tris).expect("valid closed box mesh")
}

/// Build an open shell mesh made of two planar panels separated by `gap_mm`.
pub(super) fn make_open_shell_with_gap(gap_mm: f64) -> TriangleMesh {
    let verts = vec![
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [10.0, 10.0, 0.0],
        [0.0, 10.0, 0.0],
        [10.0 + gap_mm, 0.0, 0.0],
        [20.0 + gap_mm, 0.0, 0.0],
        [20.0 + gap_mm, 10.0, 0.0],
        [10.0 + gap_mm, 10.0, 0.0],
    ];
    let tris = vec![[0, 1, 2], [0, 2, 3], [4, 5, 6], [4, 6, 7]];
    TriangleMesh::new(verts, tris).expect("valid open shell mesh")
}

/// Approximate a 3D NURBS curve projected onto XY (top view) as piecewise cubic Bezier segments
/// until max deviation is strictly below `tol_mm`. Returns `(svg_text, max_deviation_mm)`.
pub(super) fn export_curve_to_svg_cubic_beziers(
    curve: &NurbsCurve3D,
    tol_mm: f64,
) -> (String, f64) {
    let (t0, t1) = curve.domain();
    let mut segments = 2usize;
    let mut max_dev = f64::INFINITY;
    let mut path_data = String::new();
    while segments <= 256 {
        let mut cur_max = 0.0f64;
        let mut d = String::new();
        for s in 0..segments {
            let a = t0 + (t1 - t0) * (s as f64 / segments as f64);
            let b = t0 + (t1 - t0) * ((s + 1) as f64 / segments as f64);
            let dt = b - a;
            let p0 = curve.eval(a);
            let p3 = curve.eval(b);
            let d0 = curve.d1(a);
            let d3 = curve.d1(b);
            let c1 = [p0[0] + d0[0] * dt / 3.0, p0[1] + d0[1] * dt / 3.0];
            let c2 = [p3[0] - d3[0] * dt / 3.0, p3[1] - d3[1] * dt / 3.0];
            if s == 0 {
                d.push_str(&format!("M {:.4} {:.4}", p0[0] * 10.0, p0[1] * 10.0));
            }
            d.push_str(&format!(
                " C {:.4} {:.4}, {:.4} {:.4}, {:.4} {:.4}",
                c1[0] * 10.0,
                c1[1] * 10.0,
                c2[0] * 10.0,
                c2[1] * 10.0,
                p3[0] * 10.0,
                p3[1] * 10.0
            ));
            for k in 1..8 {
                let u = k as f64 / 8.0;
                let om = 1.0 - u;
                let bx = om * om * om * p0[0]
                    + 3.0 * om * om * u * c1[0]
                    + 3.0 * om * u * u * c2[0]
                    + u * u * u * p3[0];
                let by = om * om * om * p0[1]
                    + 3.0 * om * om * u * c1[1]
                    + 3.0 * om * u * u * c2[1]
                    + u * u * u * p3[1];
                let actual = curve.eval(a + u * dt);
                let dev_mm = ((bx - actual[0]).hypot(by - actual[1])) * 10.0;
                cur_max = cur_max.max(dev_mm);
            }
        }
        max_dev = cur_max;
        path_data = d;
        if max_dev < tol_mm {
            break;
        }
        segments *= 2;
    }
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\"><path d=\"{path_data}\" fill=\"none\" stroke=\"black\"/></svg>"
    );
    (svg, max_dev)
}
