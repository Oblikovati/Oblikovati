// SPDX-License-Identifier: GPL-2.0-only
//! Internal topology, ear-clipping, edge-collapse, and plane-slicing helpers
//! for `surfacing::mesh::repair` (Milestone M49 P4, #4258).

use super::{
    canonical_edge,
    io::{TriangleMesh, triangle_normal},
};
use crate::surfacing::primary_surfaces::{
    orthogonal_unit, vec_add, vec_cross, vec_dot, vec_normalize, vec_scale, vec_sub,
};
use oblikovati_foundation::PlanarRegion;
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
    visited: &mut BTreeSet<(usize, usize)>,
) -> Option<Vec<usize>> {
    let (mut loop_verts, mut curr) = (vec![start], first_next);
    visited.insert((start, curr));
    while curr != start {
        if loop_verts.contains(&curr) {
            return None;
        }
        loop_verts.push(curr);
        let cands = next_map.get(&curr)?;
        curr = cands.iter().copied().find(|&n| visited.insert((curr, n)))?;
    }
    (loop_verts.len() >= 3).then_some(loop_verts)
}

/// The triangles that close a loop, on the plane that fits it best. A loop that crosses itself on
/// that plane has no flat patch.
pub(crate) fn triangulate_boundary_loop(
    verts: &[[f64; 3]],
    loop_verts: &[usize],
) -> Result<Vec<[usize; 3]>, String> {
    let proj = project_loop_to_2d(verts, loop_verts)?;
    let tris = PlanarRegion::new(proj, Vec::new())
        .triangles()
        .map_err(|e| e.to_string())?;
    Ok(tris
        .into_iter()
        .map(|t| t.map(|at| loop_verts[at]))
        .collect())
}

fn project_loop_to_2d(verts: &[[f64; 3]], loop_verts: &[usize]) -> Result<Vec<[f64; 2]>, String> {
    let (tx, ty) = loop_projection_frame(verts, loop_verts).ok_or_else(|| {
        format!(
            "hole with {} border edges: expected a loop with an area",
            loop_verts.len()
        )
    })?;
    let origin = verts[loop_verts[0]];
    Ok(loop_verts
        .iter()
        .map(|&v| {
            let off = vec_sub(verts[v], origin);
            [vec_dot(off, tx), vec_dot(off, ty)]
        })
        .collect())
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

pub(crate) fn find_best_collapsible_edge(
    verts: &[[f64; 3]],
    tris: &[Option<[usize; 3]>],
) -> Option<(usize, usize, [f64; 3])> {
    let active: Vec<[usize; 3]> = tris.iter().filter_map(|t| *t).collect();
    let counts = count_undirected_edges(&active);
    let bdy = boundary_vertex_flags(verts.len(), &active);
    let corners = boundary_corner_flags(verts, &counts);
    let nbs = build_vertex_neighbors(verts.len(), &active);
    for (u, v) in sorted_edges_by_len_sq(verts, &counts) {
        let inc = counts.get(&(u, v)).copied().unwrap_or(0);
        if let Some(pos) =
            try_collapse_position(verts, &active, (u, v, inc), (&bdy, &corners, &nbs))
        {
            return Some((u, v, pos));
        }
    }
    None
}

fn sorted_edges_by_len_sq(
    verts: &[[f64; 3]],
    edge_counts: &BTreeMap<(usize, usize), usize>,
) -> Vec<(usize, usize)> {
    let mut edges: Vec<_> = edge_counts
        .keys()
        .map(|&(u, v)| {
            let d = vec_sub(verts[v], verts[u]);
            ((u, v), vec_dot(d, d))
        })
        .collect();
    edges.sort_by(|a, b| a.1.total_cmp(&b.1));
    edges.into_iter().map(|(e, _)| e).collect()
}

fn try_collapse_position(
    verts: &[[f64; 3]],
    active: &[[usize; 3]],
    (u, v, inc): (usize, usize, usize),
    (bdy, corners, nbs): (&[bool], &[bool], &[Vec<usize>]),
) -> Option<[f64; 3]> {
    if (bdy[u] && bdy[v] && inc > 1) || (corners[u] && corners[v]) {
        return None;
    }
    if nbs[u]
        .iter()
        .filter(|nb| nbs[v].binary_search(nb).is_ok())
        .count()
        != inc
    {
        return None;
    }
    let pos = collapse_target_point(verts, (u, v), (bdy[u], bdy[v]), (corners[u], corners[v]));
    collapse_preserves_normals(verts, active, u, v, pos).then_some(pos)
}

fn collapse_target_point(
    verts: &[[f64; 3]],
    (u, v): (usize, usize),
    (bu, bv): (bool, bool),
    (cu, cv): (bool, bool),
) -> [f64; 3] {
    if cu || (bu && !bv) {
        verts[u]
    } else if cv || (bv && !bu) {
        verts[v]
    } else {
        vec_scale(vec_add(verts[u], verts[v]), 0.5)
    }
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
        .map(|(v, nbs)| is_boundary_corner(verts, v, &nbs, cos_thresh))
        .collect()
}

fn is_boundary_corner(verts: &[[f64; 3]], v: usize, nbs: &[usize], cos_thresh: f64) -> bool {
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
}

fn collapse_preserves_normals(
    verts: &[[f64; 3]],
    tris: &[[usize; 3]],
    u: usize,
    v: usize,
    new_pos: [f64; 3],
) -> bool {
    tris.iter()
        .all(|&tri| tri_preserves_normal(verts, tri, u, v, new_pos))
}

fn tri_preserves_normal(
    verts: &[[f64; 3]],
    [a, b, c]: [usize; 3],
    u: usize,
    v: usize,
    new_pos: [f64; 3],
) -> bool {
    let (has_u, has_v) = (a == u || b == u || c == u, a == v || b == v || c == v);
    if (!has_u && !has_v) || (has_u && has_v) {
        return true;
    }
    let Some(old_n) = triangle_normal(verts, a, b, c) else {
        return true;
    };
    let pt = |k| if k == u || k == v { new_pos } else { verts[k] };
    let (pa, pb, pc) = (pt(a), pt(b), pt(c));
    vec_normalize(vec_cross(vec_sub(pb, pa), vec_sub(pc, pa)))
        .is_some_and(|new_n| vec_dot(old_n, new_n) > 0.0)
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
