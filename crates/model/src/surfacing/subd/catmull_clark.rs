// SPDX-License-Identifier: GPL-2.0-only
//! Exact Catmull-Clark subdivision with boundary rules and semi-sharp edge/vertex creases
//! (Milestone M49 P4, #4257).

use super::{SubdCage, SubdError, canonical_edge};
use std::collections::BTreeMap;

/// Subdivide a `SubdCage` by `levels` exact Catmull-Clark iterations with boundary rules and
/// semi-sharp edge/vertex creases (sharpness decrements by `1.0` per level; sharp rule when
/// `s > 0.0`, smooth rule when `s == 0.0`).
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
        let k = face.len();
        for i in 0..k {
            let v0 = face[i];
            let v1 = face[(i + 1) % k];
            vertex_faces[v0].push(fi);
            edge_faces
                .entry(canonical_edge(v0, v1))
                .or_default()
                .push(fi);
        }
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

fn subdivide_once(cage: &SubdCage) -> Result<SubdCage, SubdError> {
    let adj = build_adjacency(cage);
    let v_count = cage.vertices.len();
    let f_count = cage.faces.len();

    // 1. Face points: centroid of each face's vertices.
    let face_points: Vec<[f64; 3]> = cage
        .faces
        .iter()
        .map(|face| face_centroid(face, &cage.vertices))
        .collect();

    // 2. Edge points: smooth, boundary, or semi-sharp/sharp crease rule.
    let mut edge_point_idx: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut edge_points: Vec<[f64; 3]> = Vec::with_capacity(adj.edge_faces.len());
    let mut next_edge_creases: BTreeMap<(usize, usize), f64> = BTreeMap::new();

    for (&edge, inc_faces) in &adj.edge_faces {
        let (a, b) = edge;
        let idx = v_count + f_count + edge_points.len();
        edge_point_idx.insert(edge, idx);

        let sharpness = cage.edge_sharpness(a, b);
        let ep = compute_edge_point(
            cage.vertices[a],
            cage.vertices[b],
            inc_faces,
            &face_points,
            sharpness,
        );
        edge_points.push(ep);

        let child_sharpness = (sharpness - 1.0).max(0.0);
        if child_sharpness > 0.0 {
            next_edge_creases.insert(canonical_edge(a, idx), child_sharpness);
            next_edge_creases.insert(canonical_edge(idx, b), child_sharpness);
        }
    }

    // 3. Updated original vertices: smooth, boundary, crease, or corner rule.
    let mut new_vertices = Vec::with_capacity(v_count + f_count + edge_points.len());
    let mut next_vertex_creases = BTreeMap::new();
    for vi in 0..v_count {
        let updated = compute_vertex_point(vi, cage, &adj, &face_points);
        new_vertices.push(updated);
        let child_vs = (cage.vertex_sharpness(vi) - 1.0).max(0.0);
        if child_vs > 0.0 {
            next_vertex_creases.insert(vi, child_vs);
        }
    }
    new_vertices.extend(face_points);
    new_vertices.extend(edge_points);

    // 4. Split every k-gon face into k quads preserving CCW winding.
    let mut new_faces = Vec::with_capacity(cage.faces.iter().map(Vec::len).sum());
    for (fi, face) in cage.faces.iter().enumerate() {
        let f_pt = v_count + fi;
        let k = face.len();
        for i in 0..k {
            let v_curr = face[i];
            let v_next = face[(i + 1) % k];
            let v_prev = face[(i + k - 1) % k];
            let e_next = edge_point_idx[&canonical_edge(v_curr, v_next)];
            let e_prev = edge_point_idx[&canonical_edge(v_prev, v_curr)];
            new_faces.push(vec![v_curr, e_next, f_pt, e_prev]);
        }
    }

    let next = SubdCage {
        vertices: new_vertices,
        faces: new_faces,
        edge_creases: next_edge_creases,
        vertex_creases: next_vertex_creases,
    };
    next.validate()?;
    Ok(next)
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
    pa: [f64; 3],
    pb: [f64; 3],
    inc_faces: &[usize],
    face_points: &[[f64; 3]],
    sharpness: f64,
) -> [f64; 3] {
    let sharp = midpoint(pa, pb);
    if inc_faces.len() != 2 {
        return sharp;
    }
    let f0 = face_points[inc_faces[0]];
    let f1 = face_points[inc_faces[1]];
    let smooth = [
        0.25 * (pa[0] + pb[0] + f0[0] + f1[0]),
        0.25 * (pa[1] + pb[1] + f0[1] + f1[1]),
        0.25 * (pa[2] + pb[2] + f0[2] + f1[2]),
    ];
    if sharpness <= 0.0 {
        smooth
    } else if sharpness >= 1.0 {
        sharp
    } else {
        lerp3(smooth, sharp, sharpness)
    }
}

fn compute_vertex_point(
    vi: usize,
    cage: &SubdCage,
    adj: &CageAdjacency,
    face_points: &[[f64; 3]],
) -> [f64; 3] {
    let v = cage.vertices[vi];
    let inc_edges = &adj.vertex_edges[vi];
    let inc_faces = &adj.vertex_faces[vi];
    if inc_edges.is_empty() || inc_faces.is_empty() {
        return v;
    }

    let boundary_neighbors: Vec<usize> = inc_edges
        .iter()
        .filter(|e| adj.edge_faces[e].len() == 1)
        .map(|&(a, b)| if a == vi { b } else { a })
        .collect();

    // Boundary rule: valence-2 corners stay pinned; regular boundary vertices use (1/8, 6/8, 1/8).
    if !boundary_neighbors.is_empty() {
        if boundary_neighbors.len() == 2 && inc_edges.len() >= 3 && cage.vertex_sharpness(vi) == 0.0
        {
            let p0 = cage.vertices[boundary_neighbors[0]];
            let p1 = cage.vertices[boundary_neighbors[1]];
            return crease_vertex_pos(v, p0, p1);
        }
        return v;
    }

    let smooth = smooth_interior_vertex(v, vi, cage, inc_edges, inc_faces, face_points);
    let vs = cage.vertex_sharpness(vi);
    if vs > 0.0 {
        return lerp3(smooth, v, vs.clamp(0.0, 1.0));
    }

    let sharp_neighbors: Vec<(usize, f64)> = inc_edges
        .iter()
        .filter_map(|&(a, b)| {
            let s = cage.edge_sharpness(a, b);
            (s > 0.0).then_some((if a == vi { b } else { a }, s))
        })
        .collect();

    match sharp_neighbors.len() {
        0 | 1 => smooth,
        2 => {
            let (n0, s0) = sharp_neighbors[0];
            let (n1, s1) = sharp_neighbors[1];
            let avg_s = (0.5 * (s0 + s1)).clamp(0.0, 1.0);
            let crease = crease_vertex_pos(v, cage.vertices[n0], cage.vertices[n1]);
            lerp3(smooth, crease, avg_s)
        }
        _ => {
            let avg_s = (sharp_neighbors.iter().map(|&(_, s)| s).sum::<f64>()
                / sharp_neighbors.len() as f64)
                .clamp(0.0, 1.0);
            lerp3(smooth, v, avg_s)
        }
    }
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
    let nf = inc_faces.len() as f64;
    let mut q = [0.0; 3];
    for &fi in inc_faces {
        let fp = face_points[fi];
        q[0] += fp[0];
        q[1] += fp[1];
        q[2] += fp[2];
    }
    q = [q[0] / nf, q[1] / nf, q[2] / nf];

    let mut r = [0.0; 3];
    for &(a, b) in inc_edges {
        let other = if a == vi { b } else { a };
        let m = midpoint(v, cage.vertices[other]);
        r[0] += m[0];
        r[1] += m[1];
        r[2] += m[2];
    }
    r = [r[0] / n, r[1] / n, r[2] / n];

    [
        (q[0] + 2.0 * r[0] + (n - 3.0) * v[0]) / n,
        (q[1] + 2.0 * r[1] + (n - 3.0) * v[1]) / n,
        (q[2] + 2.0 * r[2] + (n - 3.0) * v[2]) / n,
    ]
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
