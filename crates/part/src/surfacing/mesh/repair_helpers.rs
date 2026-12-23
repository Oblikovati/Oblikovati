// SPDX-License-Identifier: GPL-2.0-only
//! Internal topology, ear-clipping, edge-collapse, and plane-slicing helpers
//! for `surfacing::mesh::repair` (Milestone M49 P4, #4258).

use super::{
    canonical_edge,
    io::{TriangleMesh, triangle_normal},
};
use crate::surfacing::primary_surfaces::{
    orthogonal_unit, vec_add, vec_cross, vec_dist, vec_dot, vec_normalize, vec_scale, vec_sub,
};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn count_undirected_edges(triangles: &[[usize; 3]]) -> BTreeMap<(usize, usize), usize> {
    let mut counts = BTreeMap::new();
    for &[a, b, c] in triangles {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            *counts.entry(canonical_edge(u, v)).or_insert(0) += 1;
        }
    }
    counts
}

pub(crate) fn boundary_vertex_flags(n: usize, triangles: &[[usize; 3]]) -> Vec<bool> {
    let mut flags = vec![false; n];
    for ((u, v), count) in count_undirected_edges(triangles) {
        if count == 1 {
            flags[u] = true;
            flags[v] = true;
        }
    }
    flags
}

pub(crate) fn build_vertex_neighbors(n: usize, triangles: &[[usize; 3]]) -> Vec<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    for &[a, b, c] in triangles {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            adj[u].push(v);
            adj[v].push(u);
        }
    }
    for list in &mut adj {
        list.sort_unstable();
        list.dedup();
    }
    adj
}

pub(crate) fn trace_boundary_loop(
    start: usize,
    first_next: usize,
    next_map: &BTreeMap<usize, Vec<usize>>,
    visited_edges: &mut BTreeSet<(usize, usize)>,
) -> Option<Vec<usize>> {
    let mut loop_verts = vec![start];
    let mut curr = first_next;
    visited_edges.insert((start, curr));

    while curr != start {
        if loop_verts.contains(&curr) {
            return None;
        }
        loop_verts.push(curr);
        let next = next_map
            .get(&curr)?
            .iter()
            .copied()
            .find(|&n| !visited_edges.contains(&(curr, n)))?;
        visited_edges.insert((curr, next));
        curr = next;
    }
    (loop_verts.len() >= 3).then_some(loop_verts)
}

pub(crate) fn triangulate_boundary_loop(
    verts: &[[f64; 3]],
    loop_verts: &[usize],
) -> Vec<[usize; 3]> {
    if loop_verts.len() == 3 {
        return vec![[loop_verts[0], loop_verts[1], loop_verts[2]]];
    }
    let Some((tx, ty)) = loop_projection_frame(verts, loop_verts) else {
        return fan_triangulate(loop_verts);
    };
    let origin = verts[loop_verts[0]];
    let proj: Vec<[f64; 2]> = loop_verts
        .iter()
        .map(|&vi| {
            let d = vec_sub(verts[vi], origin);
            [vec_dot(d, tx), vec_dot(d, ty)]
        })
        .collect();
    let signed_area2: f64 = (0..proj.len())
        .map(|i| {
            let a = proj[i];
            let b = proj[(i + 1) % proj.len()];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    let sign = if signed_area2 >= 0.0 { 1.0 } else { -1.0 };

    let mut rem: Vec<usize> = (0..loop_verts.len()).collect();
    let mut tris = Vec::with_capacity(loop_verts.len() - 2);
    while rem.len() > 3 {
        let m = rem.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (rem[(i + m - 1) % m], rem[i], rem[(i + 1) % m]);
            let (pa, pb, pc) = (proj[ia], proj[ib], proj[ic]);
            if cross2(pa, pb, pc) * sign <= crate::tolerances::SINGULARITY_TOL {
                continue;
            }
            let any_inside = rem.iter().copied().any(|k| {
                k != ia && k != ib && k != ic && point_in_tri_2d(proj[k], pa, pb, pc, sign)
            });
            if !any_inside {
                tris.push([loop_verts[ia], loop_verts[ib], loop_verts[ic]]);
                rem.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            return fan_triangulate(loop_verts);
        }
    }
    if rem.len() == 3 {
        tris.push([loop_verts[rem[0]], loop_verts[rem[1]], loop_verts[rem[2]]]);
    }
    tris
}

fn loop_projection_frame(verts: &[[f64; 3]], loop_verts: &[usize]) -> Option<([f64; 3], [f64; 3])> {
    let mut n = [0.0; 3];
    for i in 0..loop_verts.len() {
        let a = verts[loop_verts[i]];
        let b = verts[loop_verts[(i + 1) % loop_verts.len()]];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let unit_n = vec_normalize(n)?;
    let tx = orthogonal_unit(unit_n);
    let ty = vec_cross(unit_n, tx);
    Some((tx, ty))
}

fn fan_triangulate(loop_verts: &[usize]) -> Vec<[usize; 3]> {
    (1..(loop_verts.len() - 1))
        .map(|i| [loop_verts[0], loop_verts[i], loop_verts[i + 1]])
        .collect()
}

fn cross2(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn point_in_tri_2d(p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2], sign: f64) -> bool {
    cross2(a, b, p) * sign >= -crate::tolerances::SINGULARITY_TOL
        && cross2(b, c, p) * sign >= -crate::tolerances::SINGULARITY_TOL
        && cross2(c, a, p) * sign >= -crate::tolerances::SINGULARITY_TOL
}

pub(crate) fn find_best_collapsible_edge(
    verts: &[[f64; 3]],
    tris: &[Option<[usize; 3]>],
) -> Option<(usize, usize, [f64; 3])> {
    let active_tris: Vec<[usize; 3]> = tris.iter().filter_map(|t| *t).collect();
    let edge_counts = count_undirected_edges(&active_tris);
    let boundary = boundary_vertex_flags(verts.len(), &active_tris);
    let corners = boundary_corner_flags(verts, &edge_counts);
    let neighbors = build_vertex_neighbors(verts.len(), &active_tris);

    let mut edges: Vec<((usize, usize), f64)> = edge_counts
        .keys()
        .map(|&(u, v)| {
            let d = vec_sub(verts[v], verts[u]);
            ((u, v), vec_dot(d, d))
        })
        .collect();
    edges.sort_by(|a, b| a.1.total_cmp(&b.1));

    for ((u, v), _) in edges {
        let inc = edge_counts.get(&(u, v)).copied().unwrap_or(0);
        if boundary[u] && boundary[v] && inc > 1 {
            continue;
        }
        if corners[u] && corners[v] {
            continue;
        }
        let shared = neighbors[u]
            .iter()
            .filter(|nb| neighbors[v].binary_search(nb).is_ok())
            .count();
        if shared != inc {
            continue;
        }
        let new_pos = if corners[u] || (boundary[u] && !boundary[v]) {
            verts[u]
        } else if corners[v] || (boundary[v] && !boundary[u]) {
            verts[v]
        } else {
            vec_scale(vec_add(verts[u], verts[v]), 0.5)
        };
        if collapse_preserves_normals(verts, &active_tris, u, v, new_pos) {
            return Some((u, v, new_pos));
        }
    }
    None
}

fn boundary_corner_flags(
    verts: &[[f64; 3]],
    edge_counts: &BTreeMap<(usize, usize), usize>,
) -> Vec<bool> {
    let mut b_adj = vec![Vec::new(); verts.len()];
    for (&(u, v), &count) in edge_counts {
        if count == 1 {
            b_adj[u].push(v);
            b_adj[v].push(u);
        }
    }
    let cos_thresh = 15.0_f64.to_radians().cos();
    b_adj
        .into_iter()
        .enumerate()
        .map(|(v, nbs)| {
            if nbs.len() != 2 {
                return !nbs.is_empty();
            }
            let Some(d0) = vec_normalize(vec_sub(verts[nbs[0]], verts[v])) else {
                return true;
            };
            let Some(d1) = vec_normalize(vec_sub(verts[v], verts[nbs[1]])) else {
                return true;
            };
            vec_dot(d0, d1) < cos_thresh
        })
        .collect()
}

fn collapse_preserves_normals(
    verts: &[[f64; 3]],
    tris: &[[usize; 3]],
    u: usize,
    v: usize,
    new_pos: [f64; 3],
) -> bool {
    for &[a, b, c] in tris {
        let has_u = a == u || b == u || c == u;
        let has_v = a == v || b == v || c == v;
        if (!has_u && !has_v) || (has_u && has_v) {
            continue;
        }
        let Some(old_n) = triangle_normal(verts, a, b, c) else {
            continue;
        };
        let pa = if a == u || a == v { new_pos } else { verts[a] };
        let pb = if b == u || b == v { new_pos } else { verts[b] };
        let pc = if c == u || c == v { new_pos } else { verts[c] };
        let Some(new_n) = vec_normalize(vec_cross(vec_sub(pb, pa), vec_sub(pc, pa))) else {
            return false;
        };
        if vec_dot(old_n, new_n) <= 0.0 {
            return false;
        }
    }
    true
}

pub(crate) fn compact_mesh(verts: &[[f64; 3]], tris: &[Option<[usize; 3]>]) -> TriangleMesh {
    let mut remap: BTreeMap<usize, usize> = BTreeMap::new();
    let mut out_verts = Vec::new();
    let mut out_tris = Vec::new();
    for &[a, b, c] in tris.iter().flatten() {
        let mut map = |vi: usize| -> usize {
            *remap.entry(vi).or_insert_with(|| {
                let idx = out_verts.len();
                out_verts.push(verts[vi]);
                idx
            })
        };
        out_tris.push([map(a), map(b), map(c)]);
    }
    TriangleMesh {
        vertices: out_verts,
        triangles: out_tris,
    }
}

pub(crate) fn intersect_triangle_plane(
    pts: [[f64; 3]; 3],
    origin: [f64; 3],
    normal: [f64; 3],
) -> Option<([f64; 3], [f64; 3])> {
    let eps = crate::tolerances::SINGULARITY_TOL;
    let d = [
        vec_dot(vec_sub(pts[0], origin), normal),
        vec_dot(vec_sub(pts[1], origin), normal),
        vec_dot(vec_sub(pts[2], origin), normal),
    ];
    let mut hits: Vec<[f64; 3]> = Vec::new();
    for (i, j) in [(0, 1), (1, 2), (2, 0)] {
        if d[i].abs() <= eps {
            push_unique_point(&mut hits, pts[i], crate::tolerances::DIRECTION_TOL);
        } else if (d[i] > 0.0 && d[j] < 0.0) || (d[i] < 0.0 && d[j] > 0.0) {
            let t = d[i] / (d[i] - d[j]);
            let p = vec_add(pts[i], vec_scale(vec_sub(pts[j], pts[i]), t));
            push_unique_point(&mut hits, p, crate::tolerances::DIRECTION_TOL);
        }
    }
    if hits.len() >= 2 && vec_dist(hits[0], hits[1]) > crate::tolerances::SINGULARITY_TOL {
        Some((hits[0], hits[1]))
    } else {
        None
    }
}

fn push_unique_point(pts: &mut Vec<[f64; 3]>, p: [f64; 3], tol: f64) {
    if !pts.iter().any(|&q| vec_dist(p, q) <= tol) {
        pts.push(p);
    }
}

pub(crate) fn chain_segments_into_polylines(
    segments: &[([f64; 3], [f64; 3])],
    tol: f64,
) -> Vec<Vec<[f64; 3]>> {
    let mut used = vec![false; segments.len()];
    let mut polylines = Vec::new();
    for start in 0..segments.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut chain = vec![segments[start].0, segments[start].1];
        loop {
            let mut extended = false;
            for (i, &(a, b)) in segments.iter().enumerate() {
                if used[i] {
                    continue;
                }
                let head = chain[0];
                let tail = *chain.last().unwrap_or(&head);
                if vec_dist(tail, a) <= tol {
                    chain.push(b);
                } else if vec_dist(tail, b) <= tol {
                    chain.push(a);
                } else if vec_dist(head, b) <= tol {
                    chain.insert(0, a);
                } else if vec_dist(head, a) <= tol {
                    chain.insert(0, b);
                } else {
                    continue;
                }
                used[i] = true;
                extended = true;
            }
            if !extended {
                break;
            }
        }
        polylines.push(chain);
    }
    polylines
}
