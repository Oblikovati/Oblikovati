// SPDX-License-Identifier: GPL-2.0-only
//! Exact Catmull-Clark subdivision with boundary rules and semi-sharp edge/vertex creases
//! (Milestone M49 P4, #4257).

use super::{SubdCage, SubdError, cage::FULL_CREASE, canonical_edge};
use std::collections::BTreeMap;

/// Subdivide a `SubdCage` by `levels` exact Catmull-Clark iterations with boundary rules and
/// edge/vertex creases. A sharpness of `1.0` stays sharp in all levels; a smaller one mixes the
/// sharp and the smooth rule in the first level only.
///
/// Example: `let fine = catmull_clark_subdivide(&cage, 2)?;`
pub fn catmull_clark_subdivide(cage: &SubdCage, levels: usize) -> Result<SubdCage, SubdError> {
    cage.validate()?;
    let mut current = cage.clone();
    for _ in 0..levels {
        current = subdivide_once(&current)?;
    }
    Ok(current)
}

/// The cage after `levels`, and the vertices on the path that comes from `edge`.
pub(super) fn subdivide_with_chain(
    cage: &SubdCage,
    levels: usize,
    edge: [usize; 2],
) -> Result<(SubdCage, Vec<usize>), SubdError> {
    let (mut current, mut chain) = (cage.clone(), edge.to_vec());
    for _ in 0..levels {
        chain = refined_chain(&current, &chain)?;
        current = subdivide_once(&current)?;
    }
    Ok((current, chain))
}

/// A vertex keeps its number, and the points of the edges come after those of the faces.
fn refined_chain(cage: &SubdCage, chain: &[usize]) -> Result<Vec<usize>, SubdError> {
    let base = cage.vertices.len() + cage.faces.len();
    let edges = build_adjacency(cage).edge_faces;
    let mut fine = vec![chain[0]];
    for ends in chain.windows(2) {
        let edge = canonical_edge(ends[0], ends[1]);
        let at = edges.keys().position(|other| *other == edge);
        let missing = || SubdError::InvalidCage(format!("vertices {ends:?}: expected an edge"));
        fine.extend([base + at.ok_or_else(missing)?, ends[1]]);
    }
    Ok(fine)
}

struct CageAdjacency {
    edge_faces: BTreeMap<(usize, usize), Vec<usize>>,
    vertex_faces: Vec<Vec<usize>>,
    vertex_edges: Vec<Vec<(usize, usize)>>,
}

fn build_adjacency(cage: &SubdCage) -> CageAdjacency {
    let v_count = cage.vertices.len();
    let mut edge_faces: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    let mut vertex_faces = vec![Vec::new(); v_count];
    for (fi, face) in cage.faces.iter().enumerate() {
        register_face_adjacency(fi, face, &mut edge_faces, &mut vertex_faces);
    }
    let mut vertex_edges = vec![Vec::new(); v_count];
    for &(a, b) in edge_faces.keys() {
        vertex_edges[a].push((a, b));
        vertex_edges[b].push((a, b));
    }
    CageAdjacency {
        edge_faces,
        vertex_faces,
        vertex_edges,
    }
}

fn register_face_adjacency(
    fi: usize,
    face: &[usize],
    edge_faces: &mut BTreeMap<(usize, usize), Vec<usize>>,
    vertex_faces: &mut [Vec<usize>],
) {
    let k = face.len();
    for i in 0..k {
        let (v0, v1) = (face[i], face[(i + 1) % k]);
        vertex_faces[v0].push(fi);
        edge_faces
            .entry(canonical_edge(v0, v1))
            .or_default()
            .push(fi);
    }
}

fn subdivide_once(cage: &SubdCage) -> Result<SubdCage, SubdError> {
    let adj = build_adjacency(cage);
    let face_pts: Vec<_> = cage
        .faces
        .iter()
        .map(|f| face_centroid(f, &cage.vertices))
        .collect();
    let (edge_pts, edge_idx, edge_creases) = build_edge_points(cage, &adj, &face_pts);
    let (mut vertices, vertex_creases) = build_updated_vertices(cage, &adj, &face_pts);
    vertices.extend(face_pts.into_iter().chain(edge_pts));
    let faces = split_faces_into_quads(cage, &edge_idx);
    let next = SubdCage {
        vertices,
        faces,
        edge_creases,
        vertex_creases,
    };
    next.validate()?;
    Ok(next)
}

type EdgePointBuild = (
    Vec<[f64; 3]>,
    BTreeMap<(usize, usize), usize>,
    BTreeMap<(usize, usize), f64>,
);

fn build_edge_points(cage: &SubdCage, adj: &CageAdjacency, fp: &[[f64; 3]]) -> EdgePointBuild {
    let base = cage.vertices.len() + cage.faces.len();
    let (mut idx_map, mut pts, mut creases) = (BTreeMap::new(), Vec::new(), BTreeMap::new());
    for (&(a, b), inc) in &adj.edge_faces {
        let idx = base + pts.len();
        idx_map.insert((a, b), idx);
        let s = cage.edge_sharpness(a, b);
        pts.push(compute_edge_point(
            (cage.vertices[a], cage.vertices[b]),
            inc,
            fp,
            s,
        ));
        record_child_edge_creases(&mut creases, (a, b), idx, s);
    }
    (pts, idx_map, creases)
}

fn record_child_edge_creases(
    creases: &mut BTreeMap<(usize, usize), f64>,
    (a, b): (usize, usize),
    idx: usize,
    sharpness: f64,
) {
    let child = child_sharpness(sharpness);
    if child > 0.0 {
        creases.insert(canonical_edge(a, idx), child);
        creases.insert(canonical_edge(idx, b), child);
    }
}

/// A full crease stays in each level, thus it is an edge of the limit surface. A part of a crease
/// has an effect on one level only. Without the first rule, a full crease was a small round (#4405).
fn child_sharpness(sharpness: f64) -> f64 {
    if sharpness >= FULL_CREASE {
        sharpness
    } else {
        0.0
    }
}

fn build_updated_vertices(
    cage: &SubdCage,
    adj: &CageAdjacency,
    face_points: &[[f64; 3]],
) -> (Vec<[f64; 3]>, BTreeMap<usize, f64>) {
    let mut verts = Vec::with_capacity(cage.vertices.len());
    let mut creases = BTreeMap::new();
    for vi in 0..cage.vertices.len() {
        verts.push(compute_vertex_point(vi, cage, adj, face_points));
        let child = child_sharpness(cage.vertex_sharpness(vi));
        if child > 0.0 {
            creases.insert(vi, child);
        }
    }
    (verts, creases)
}

fn split_faces_into_quads(
    cage: &SubdCage,
    edge_point_idx: &BTreeMap<(usize, usize), usize>,
) -> Vec<Vec<usize>> {
    let v_count = cage.vertices.len();
    let mut new_faces = Vec::with_capacity(cage.faces.iter().map(Vec::len).sum());
    for (fi, face) in cage.faces.iter().enumerate() {
        let (f_pt, k) = (v_count + fi, face.len());
        for i in 0..k {
            let (v_curr, v_next, v_prev) = (face[i], face[(i + 1) % k], face[(i + k - 1) % k]);
            let e_next = edge_point_idx[&canonical_edge(v_curr, v_next)];
            let e_prev = edge_point_idx[&canonical_edge(v_prev, v_curr)];
            new_faces.push(vec![v_curr, e_next, f_pt, e_prev]);
        }
    }
    new_faces
}

fn face_centroid(face: &[usize], vertices: &[[f64; 3]]) -> [f64; 3] {
    let inv = 1.0 / face.len() as f64;
    let mut sum = [0.0; 3];
    for &vi in face {
        let p = vertices[vi];
        sum[0] += p[0];
        sum[1] += p[1];
        sum[2] += p[2];
    }
    [sum[0] * inv, sum[1] * inv, sum[2] * inv]
}

fn compute_edge_point(
    (pa, pb): ([f64; 3], [f64; 3]),
    inc_faces: &[usize],
    face_points: &[[f64; 3]],
    sharpness: f64,
) -> [f64; 3] {
    let sharp = midpoint(pa, pb);
    if inc_faces.len() != 2 {
        return sharp;
    }
    let (f0, f1) = (face_points[inc_faces[0]], face_points[inc_faces[1]]);
    let smooth = [0, 1, 2].map(|c| 0.25 * (pa[c] + pb[c] + f0[c] + f1[c]));
    lerp3(smooth, sharp, sharpness.clamp(0.0, 1.0))
}

fn compute_vertex_point(
    vi: usize,
    cage: &SubdCage,
    adj: &CageAdjacency,
    fp: &[[f64; 3]],
) -> [f64; 3] {
    let v = cage.vertices[vi];
    let (edges, faces) = (&adj.vertex_edges[vi], &adj.vertex_faces[vi]);
    if edges.is_empty() || faces.is_empty() {
        return v;
    }
    if let Some(pos) = boundary_vertex_point(vi, cage, adj) {
        return pos;
    }
    let smooth = smooth_interior_vertex(v, vi, cage, edges, faces, fp);
    interior_vertex_final(vi, v, smooth, cage, edges)
}

fn interior_vertex_final(
    vi: usize,
    v: [f64; 3],
    smooth: [f64; 3],
    cage: &SubdCage,
    edges: &[(usize, usize)],
) -> [f64; 3] {
    let vs = cage.vertex_sharpness(vi);
    if vs > 0.0 {
        lerp3(smooth, v, vs.clamp(0.0, 1.0))
    } else {
        interior_crease_blend(vi, v, smooth, cage, edges)
    }
}

fn boundary_vertex_point(vi: usize, cage: &SubdCage, adj: &CageAdjacency) -> Option<[f64; 3]> {
    let inc_edges = &adj.vertex_edges[vi];
    let bdy: Vec<usize> = inc_edges
        .iter()
        .filter(|e| adj.edge_faces[e].len() == 1)
        .map(|&(a, b)| if a == vi { b } else { a })
        .collect();
    if bdy.is_empty() {
        return None;
    }
    let v = cage.vertices[vi];
    if bdy.len() == 2 && inc_edges.len() >= 3 && cage.vertex_sharpness(vi) == 0.0 {
        return Some(crease_vertex_pos(
            v,
            cage.vertices[bdy[0]],
            cage.vertices[bdy[1]],
        ));
    }
    Some(v)
}

fn interior_crease_blend(
    vi: usize,
    v: [f64; 3],
    smooth: [f64; 3],
    cage: &SubdCage,
    inc_edges: &[(usize, usize)],
) -> [f64; 3] {
    let sharp = sharp_edge_neighbors(vi, cage, inc_edges);
    match sharp.as_slice() {
        [] | [_] => smooth,
        [(n0, s0), (n1, s1)] => {
            let crease = crease_vertex_pos(v, cage.vertices[*n0], cage.vertices[*n1]);
            lerp3(smooth, crease, (0.5 * (s0 + s1)).clamp(0.0, 1.0))
        }
        many => {
            let avg_s = many.iter().map(|&(_, s)| s).sum::<f64>() / many.len() as f64;
            lerp3(smooth, v, avg_s.clamp(0.0, 1.0))
        }
    }
}

fn sharp_edge_neighbors(
    vi: usize,
    cage: &SubdCage,
    inc_edges: &[(usize, usize)],
) -> Vec<(usize, f64)> {
    inc_edges
        .iter()
        .filter_map(|&(a, b)| {
            let s = cage.edge_sharpness(a, b);
            (s > 0.0).then_some((if a == vi { b } else { a }, s))
        })
        .collect()
}

fn smooth_interior_vertex(
    v: [f64; 3],
    vi: usize,
    cage: &SubdCage,
    inc_edges: &[(usize, usize)],
    inc_faces: &[usize],
    face_points: &[[f64; 3]],
) -> [f64; 3] {
    let n = inc_edges.len() as f64;
    let q = avg_face_points(inc_faces, face_points);
    let r = avg_edge_midpoints(v, vi, cage, inc_edges);
    [0, 1, 2].map(|c| (q[c] + 2.0 * r[c] + (n - 3.0) * v[c]) / n)
}

fn avg_face_points(inc_faces: &[usize], face_points: &[[f64; 3]]) -> [f64; 3] {
    let inv = 1.0 / inc_faces.len() as f64;
    let mut sum = [0.0; 3];
    for &fi in inc_faces {
        for c in 0..3 {
            sum[c] += face_points[fi][c];
        }
    }
    sum.map(|x| x * inv)
}

fn avg_edge_midpoints(
    v: [f64; 3],
    vi: usize,
    cage: &SubdCage,
    inc_edges: &[(usize, usize)],
) -> [f64; 3] {
    let inv = 1.0 / inc_edges.len() as f64;
    let mut sum = [0.0; 3];
    for &(a, b) in inc_edges {
        let m = midpoint(v, cage.vertices[if a == vi { b } else { a }]);
        for c in 0..3 {
            sum[c] += m[c];
        }
    }
    sum.map(|x| x * inv)
}

fn crease_vertex_pos(v: [f64; 3], p0: [f64; 3], p1: [f64; 3]) -> [f64; 3] {
    [
        0.125 * p0[0] + 0.75 * v[0] + 0.125 * p1[0],
        0.125 * p0[1] + 0.75 * v[1] + 0.125 * p1[1],
        0.125 * p0[2] + 0.75 * v[2] + 0.125 * p1[2],
    ]
}

fn midpoint(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        0.5 * (a[0] + b[0]),
        0.5 * (a[1] + b[1]),
        0.5 * (a[2] + b[2]),
    ]
}

fn lerp3(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    let s = 1.0 - t;
    [
        s * a[0] + t * b[0],
        s * a[1] + t * b[1],
        s * a[2] + t * b[2],
    ]
}
