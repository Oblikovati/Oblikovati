// SPDX-License-Identifier: GPL-2.0-only
//! Triangle-mesh horizon/boundary silhouette extraction and 2D segment cleanup (#4261).

use super::super::project::project_3d_point;
use oblikovati_api::wire::FacetSetResult;
use oblikovati_model::{
    sketch::SketchPlane,
    surfacing::mesh::{TriangleMesh, weld_duplicate_vertices},
    vec3::dot as dot3,
};
use std::collections::BTreeMap;

const MIN_SEG_LEN_2D: f64 = 1e-5; // tol:geom minimum projected 2D silhouette segment length in cm
const NORMAL_EPS: f64 = 1e-7; // tol:numeric horizon normal-dot straddle band
const WELD_VERTEX_TOL_CM: f64 = 1e-6; // tol:mesh vertex weld tolerance for silhouette horizon detection
const COLLINEAR_CROSS_EPS: f64 = 1e-4; // tol:geom collinearity sine threshold for 2D silhouette merge

pub(super) type Segment2D = ([f64; 2], [f64; 2]);

pub(super) fn extract_silhouette_from_facets(
    facets: &FacetSetResult,
    plane: SketchPlane,
    view_dir: [f64; 3],
    include_boundary: bool,
    out: &mut Vec<Segment2D>,
) {
    let Some(mesh) = build_welded_mesh(facets) else {
        return;
    };
    let tri_dots: Vec<f64> = mesh
        .face_normals()
        .iter()
        .map(|&n| dot3(n, view_dir))
        .collect();
    let edge_tris = build_edge_triangles(&mesh);
    for ((u, v), tris) in edge_tris {
        let is_boundary = tris.len() == 1;
        let is_horizon = tris.len() >= 2 && normals_straddle_view(&tris, &tri_dots);
        if is_horizon || (include_boundary && is_boundary) {
            push_projected_segment(plane, mesh.vertices[u], mesh.vertices[v], out);
        }
    }
}

fn build_welded_mesh(facets: &FacetSetResult) -> Option<TriangleMesh> {
    let coords = facets.vertex_coordinates.as_deref()?;
    let indices = facets.vertex_indices.as_deref()?;
    let vertices: Vec<[f64; 3]> = coords.as_chunks::<3>().0.to_vec();
    let triangles = valid_triangles(indices, vertices.len());
    let raw_mesh = TriangleMesh::new(vertices, triangles).ok()?;
    weld_duplicate_vertices(&raw_mesh, WELD_VERTEX_TOL_CM).ok()
}

fn valid_triangles(indices: &[i64], vertex_count: usize) -> Vec<[usize; 3]> {
    indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter_map(|&[t0, t1, t2]| {
            let (a, b, c) = (
                usize::try_from(t0).ok()?,
                usize::try_from(t1).ok()?,
                usize::try_from(t2).ok()?,
            );
            (a < vertex_count && b < vertex_count && c < vertex_count).then_some([a, b, c])
        })
        .collect()
}

fn build_edge_triangles(mesh: &TriangleMesh) -> BTreeMap<(usize, usize), Vec<usize>> {
    let mut edge_tris: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (ti, &[a, b, c]) in mesh.triangles.iter().enumerate() {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            edge_tris.entry((u.min(v), u.max(v))).or_default().push(ti);
        }
    }
    edge_tris
}

fn push_projected_segment(
    plane: SketchPlane,
    a3: [f64; 3],
    b3: [f64; 3],
    out: &mut Vec<Segment2D>,
) {
    let a2 = project_3d_point(plane, a3);
    let b2 = project_3d_point(plane, b3);
    if dist2(a2, b2) >= MIN_SEG_LEN_2D {
        out.push((a2, b2));
    }
}

fn normals_straddle_view(tris: &[usize], tri_dots: &[f64]) -> bool {
    let (mut has_pos, mut has_neg, mut has_zero) = (false, false, false);
    for &ti in tris {
        let d = tri_dots[ti];
        if d > NORMAL_EPS {
            has_pos = true;
        } else if d < -NORMAL_EPS {
            has_neg = true;
        } else {
            has_zero = true;
        }
    }
    (has_pos && has_neg) || (has_zero && (has_pos || has_neg))
}

pub(super) fn dedup_segments_2d(segs: &mut Vec<Segment2D>) {
    let mut unique: Vec<Segment2D> = Vec::with_capacity(segs.len());
    for &(a, b) in segs.iter() {
        let dup = unique.iter().any(|&(ua, ub)| {
            (dist2(a, ua) < MIN_SEG_LEN_2D && dist2(b, ub) < MIN_SEG_LEN_2D)
                || (dist2(a, ub) < MIN_SEG_LEN_2D && dist2(b, ua) < MIN_SEG_LEN_2D)
        });
        if !dup {
            unique.push((a, b));
        }
    }
    *segs = unique;
}

pub(super) fn simplify_collinear_segments(mut out: Vec<Segment2D>) -> Vec<Segment2D> {
    while merge_first_collinear_pair(&mut out) {}
    out
}

fn merge_first_collinear_pair(out: &mut Vec<Segment2D>) -> bool {
    for i in 0..out.len() {
        if let Some((j, merged)) = find_collinear_partner(out, i) {
            out[i] = merged;
            out.remove(j);
            return true;
        }
    }
    false
}

fn find_collinear_partner(segs: &[Segment2D], i: usize) -> Option<(usize, Segment2D)> {
    ((i + 1)..segs.len()).find_map(|j| try_merge_collinear(segs[i], segs[j]).map(|m| (j, m)))
}

fn try_merge_collinear(s1: Segment2D, s2: Segment2D) -> Option<Segment2D> {
    let (p0, shared, p1) = shared_endpoint_order(s1, s2)?;
    let u = [shared[0] - p0[0], shared[1] - p0[1]];
    let v = [p1[0] - shared[0], p1[1] - shared[1]];
    let (lu, lv) = (u[0].hypot(u[1]), v[0].hypot(v[1]));
    if lu < MIN_SEG_LEN_2D || lv < MIN_SEG_LEN_2D {
        return None;
    }
    let cross = (u[0] * v[1] - u[1] * v[0]).abs() / (lu * lv);
    let dot = (u[0] * v[0] + u[1] * v[1]) / (lu * lv);
    (cross < COLLINEAR_CROSS_EPS && dot > 0.999).then_some((p0, p1))
}

fn shared_endpoint_order(
    (a, b): Segment2D,
    (c, d): Segment2D,
) -> Option<([f64; 2], [f64; 2], [f64; 2])> {
    if dist2(b, c) < MIN_SEG_LEN_2D {
        Some((a, b, d))
    } else if dist2(b, d) < MIN_SEG_LEN_2D {
        Some((a, b, c))
    } else if dist2(a, c) < MIN_SEG_LEN_2D {
        Some((b, a, d))
    } else if dist2(a, d) < MIN_SEG_LEN_2D {
        Some((b, a, c))
    } else {
        None
    }
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
