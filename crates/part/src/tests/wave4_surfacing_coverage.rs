// SPDX-License-Identifier: GPL-2.0-only
//! Wave 4 surfacing coverage tests: large-mesh spatial clustering decimation and CV UVN sculpting
//! (Milestone M50).

use crate::feature::surfacing_feature::{
    CvSculptOffset, SurfacingFeatureDefinition, SurfacingOperation, local_cv_uvn_frame,
};
use crate::surfacing::mesh::{TriangleMesh, decimate_mesh_shortest_edge};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, primitive_plane, primitive_plane_with_options,
};
use crate::vec3;
use serde::{Serialize, de::DeserializeOwned};

const O: [f64; 3] = [0.0; 3];
const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];

fn near(a: [f64; 3], b: [f64; 3]) {
    assert!(vec3::dist(a, b) <= 1e-6, "{a:?} != {b:?}");
}

fn json_rt<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(val: &T) -> String {
    let s = serde_json::to_string(val).expect("serialize");
    assert_eq!(&serde_json::from_str::<T>(&s).expect("deserialize"), val);
    s
}

fn bilinear_patch(r0: [[f64; 3]; 2], r1: [[f64; 3]; 2]) -> NurbsSurfacePatch {
    let k = vec![0.0, 0.0, 1.0, 1.0];
    NurbsSurfacePatch::new(1, 1, k.clone(), k, vec![r0.to_vec(), r1.to_vec()], None).unwrap()
}

fn make_grid_mesh(nx: usize, ny: usize, w: f64, h: f64) -> TriangleMesh {
    let mut verts = Vec::with_capacity((nx + 1) * (ny + 1));
    for iy in 0..=ny {
        let y = h * (iy as f64) / (ny as f64);
        for ix in 0..=nx {
            verts.push([w * (ix as f64) / (nx as f64), y, 0.0]);
        }
    }
    let row = nx + 1;
    let mut tris = Vec::with_capacity(nx * ny * 2);
    for iy in 0..ny {
        for ix in 0..nx {
            let v00 = iy * row + ix;
            let v01 = v00 + row;
            tris.push([v00, v00 + 1, v01 + 1]);
            tris.push([v00, v01 + 1, v01]);
        }
    }
    TriangleMesh::new(verts, tris).expect("grid mesh")
}

fn bumpy_bicubic_patch() -> NurbsSurfacePatch {
    let mut p = primitive_plane_with_options(O, X, Y, 10.0, 10.0, Some(3), Some(1)).unwrap();
    p.cv_grid[1][1][2] = 2.0;
    p.cv_grid[2][2][2] = -2.0;
    p
}

fn cv_off(u_index: usize, v_index: usize, delta_uvn: [f64; 3]) -> CvSculptOffset {
    CvSculptOffset {
        u_index,
        v_index,
        delta_uvn,
        weight: None,
    }
}

fn sculpt(
    base: &NurbsSurfacePatch,
    offsets: Vec<CvSculptOffset>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    SurfacingOperation::CvSculpt {
        base_surface: base.clone(),
        offsets,
        falloff: None,
        symmetry: None,
    }
    .build_patch()
}

#[test]
fn decimate_large_mesh_grid_refinement_hashmap_and_guards() {
    // 72x72x2 = 10_368 triangles triggers spatial vertex clustering (> 10_000 threshold).
    let strip = make_grid_mesh(72, 72, 100.0, 1.0);
    assert_eq!(strip.triangles.len(), 10_368);
    let z0 = decimate_mesh_shortest_edge(&strip, 0).unwrap();
    assert_eq!(z0.triangles.len(), 10_368);
    // Thin strip exceeds 12% first-pass ratio deviation so the refinement pass runs.
    let refined = decimate_mesh_shortest_edge(&strip, 400).unwrap();
    assert!(!refined.triangles.is_empty() && refined.triangles.len() < strip.triangles.len());
    refined.validate().unwrap();

    let square = make_grid_mesh(72, 72, 10.0, 10.0);
    let reduced = decimate_mesh_shortest_edge(&square, 500).unwrap();
    assert!(!reduced.triangles.is_empty() && reduced.triangles.len() < 1500);
    let (lo, hi) = reduced.bounding_box().unwrap();
    assert!(lo[0] >= -1e-9 && hi[0] <= 10.0 + 1e-9 && lo[1] >= -1e-9 && hi[1] <= 10.0 + 1e-9);

    // Zero-area >10_000-triangle mesh returns unchanged via area <= SQUARED_LENGTH_TOL guard.
    let zverts = vec![O, X, [2.0, 0.0, 0.0]];
    let zero_area = TriangleMesh::new(zverts, vec![[0, 1, 2]; 10_001]).unwrap();
    let keep = decimate_mesh_shortest_edge(&zero_area, 100).unwrap();
    assert_eq!(keep.triangles.len(), 10_001);

    // Outlier triangle expands bbox to 100^3 -> total_cells > 8_000_000 (HashMap branch).
    let mut sparse = square;
    let b = sparse.vertices.len();
    sparse.vertices.push([100.0, 100.0, 100.0]);
    sparse.vertices.push([100.01, 100.0, 100.0]);
    sparse.vertices.push([100.0, 100.01, 100.0]);
    sparse.triangles.push([b, b + 1, b + 2]);
    let hashed = decimate_mesh_shortest_edge(&sparse, 4000).unwrap();
    assert!(!hashed.triangles.is_empty() && hashed.triangles.len() < sparse.triangles.len());
    hashed.validate().unwrap();
}

#[test]
fn cv_sculpt_offsets_frames_poles_and_refusals() {
    let base = bumpy_bicubic_patch();
    let off = cv_off(1, 2, [0.5, -0.25, 1.25]);
    assert!(json_rt(&off).contains("deltaUvn"));

    let op = SurfacingOperation::CvSculpt {
        base_surface: base.clone(),
        offsets: vec![off],
        falloff: None,
        symmetry: None,
    };
    assert!(op.is_in_place_edit());
    let sculpted = op.build_patch().unwrap();
    let (eu, ev, en) = local_cv_uvn_frame(&base, 1, 2);
    let d_uv = vec3::add(vec3::scale(eu, 0.5), vec3::scale(ev, -0.25));
    let expected = vec3::add(base.cv_grid[1][2], vec3::add(d_uv, vec3::scale(en, 1.25)));
    near(sculpted.cv_grid[1][2], expected);
    near(sculpted.cv_grid[0][0], base.cv_grid[0][0]);
    assert!(SurfacingFeatureDefinition::new(op).is_ok());
    assert_eq!(sculpt(&base, vec![]).unwrap().cv_grid, base.cv_grid);

    // Refusals: <2x2 CV grid, out-of-bounds u/v, and non-finite displacements.
    let mut tiny = bilinear_patch([O, O], [O, O]);
    tiny.cv_grid.truncate(1);
    let e = sculpt(&tiny, vec![]).unwrap_err();
    assert!(matches!(e, PrimarySurfaceError::InvalidInput(ref m) if m.contains("2x2")));
    for bad in [
        cv_off(4, 0, O),
        cv_off(0, 4, O),
        cv_off(0, 0, [f64::NAN, 0.0, 0.0]),
        cv_off(0, 0, [0.0, f64::INFINITY, 0.0]),
    ] {
        let r = sculpt(&base, vec![bad]);
        assert!(matches!(r, Err(PrimarySurfaceError::InvalidInput(_))));
    }

    // local_cv_uvn_frame: regular, out-of-range greville, pole alpha fallback, and hull fallbacks.
    let plane = primitive_plane(O, X, Y, 4.0, 4.0).unwrap();
    let (u0, v0, n0) = local_cv_uvn_frame(&plane, 0, 0);
    near(u0, X);
    near(v0, Y);
    near(n0, Z);
    near(local_cv_uvn_frame(&plane, 10, 0).2, Z);

    let fan = bilinear_patch([O, O], [[2.0, 0.0, 0.0], [2.0, 2.0, 0.0]]);
    near(local_cv_uvn_frame(&fan, 0, 0).2, Z);
    let collapsed = bilinear_patch([[1.0, 2.0, 3.0]; 2], [[1.0, 2.0, 3.0]; 2]);
    let (cu, cv, cn) = local_cv_uvn_frame(&collapsed, 0, 0);
    near(cu, X);
    assert!(vec3::dot(cu, cv).abs() < 1e-9 && (vec3::norm(cn) - 1.0).abs() < 1e-9);
    let z_line = bilinear_patch([O, O], [[0.0, 0.0, 5.0]; 2]);
    let (zu, zv, zn) = local_cv_uvn_frame(&z_line, 0, 0);
    near(zu, Z);
    assert!(vec3::dot(zu, zv).abs() < 1e-9 && (vec3::norm(zn) - 1.0).abs() < 1e-9);
    let par = bilinear_patch([O, X], [X, [2.0, 0.0, 0.0]]);
    let (pu, pv, pn) = local_cv_uvn_frame(&par, 0, 0);
    near(pu, X);
    near(pv, X);
    assert!(vec3::dot(pu, pn).abs() < 1e-9 && (vec3::norm(pn) - 1.0).abs() < 1e-9);
}
