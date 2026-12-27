// SPDX-License-Identifier: GPL-2.0-only
//! Scan mesh repair, hole filling, Taubin smoothing, shortest-edge decimation,
//! and planar cross-section slicing (Milestone M49 P4, #4258).

use super::{
    MeshError, canonical_edge,
    decimate_large::decimate_mesh_spatial_clustering,
    io::TriangleMesh,
    repair_helpers::{
        boundary_vertex_flags, build_vertex_neighbors, compact_mesh, count_undirected_edges,
        find_best_collapsible_edge, trace_boundary_loop, triangulate_boundary_loop,
    },
};
use crate::surfacing::primary_surfaces::{vec_add, vec_dist, vec_scale, vec_sub};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Output of `fill_planar_boundary_holes`, pairing the repaired mesh with hole-fill metrics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HoleFillReport {
    pub mesh: TriangleMesh,
    pub holes_filled: usize,
    pub triangles_added: usize,
    /// The reason for each hole that stays open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes_refused: Vec<String>,
}

/// Weld duplicate vertices within Euclidean `tolerance` and drop collapsed triangles.
///
/// Example: `let clean = weld_duplicate_vertices(&mesh, 1e-6)?;`
pub fn weld_duplicate_vertices(
    mesh: &TriangleMesh,
    tolerance: f64,
) -> Result<TriangleMesh, MeshError> {
    mesh.validate()?;
    if !tolerance.is_finite() || tolerance < 0.0 {
        return Err(MeshError::InvalidParameter(format!(
            "weld tolerance must be finite and >= 0, got {tolerance}"
        )));
    }
    let cell = tolerance.max(crate::tolerances::SINGULARITY_TOL);
    let mut grid: BTreeMap<(i64, i64, i64), Vec<usize>> = BTreeMap::new();
    let mut new_verts: Vec<[f64; 3]> = Vec::new();
    let mut remap = vec![0usize; mesh.vertices.len()];

    for (vi, &p) in mesh.vertices.iter().enumerate() {
        let key = grid_cell(p, cell);
        let mut found = None;
        'search: for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let Some(bucket) = grid.get(&(key.0 + dx, key.1 + dy, key.2 + dz)) else {
                        continue;
                    };
                    for &rep in bucket {
                        if vec_dist(p, new_verts[rep]) <= tolerance {
                            found = Some(rep);
                            break 'search;
                        }
                    }
                }
            }
        }
        let target = match found {
            Some(rep) => rep,
            None => {
                let idx = new_verts.len();
                new_verts.push(p);
                grid.entry(key).or_default().push(idx);
                idx
            }
        };
        remap[vi] = target;
    }

    let triangles = mesh
        .triangles
        .iter()
        .filter_map(|&[a, b, c]| {
            let (na, nb, nc) = (remap[a], remap[b], remap[c]);
            (na != nb && nb != nc && nc != na).then_some([na, nb, nc])
        })
        .collect();
    Ok(TriangleMesh {
        vertices: new_verts,
        triangles,
    })
}

/// Detect closed open-boundary loops with at most `max_hole_edges` border edges and
/// close each qualifying planar hole with triangles.
///
/// Example: `let report = fill_planar_boundary_holes_with_max_size(&mesh, 150)?;`
pub fn fill_planar_boundary_holes_with_max_size(
    mesh: &TriangleMesh,
    max_hole_edges: usize,
) -> Result<HoleFillReport, MeshError> {
    mesh.validate()?;
    let edge_counts = count_undirected_edges(&mesh.triangles);
    let mut next_map: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &[a, b, c] in &mesh.triangles {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            if edge_counts.get(&canonical_edge(u, v)) == Some(&1) {
                // Reverse half-edge so the hole patch matches the mesh winding.
                next_map.entry(v).or_default().push(u);
            }
        }
    }

    let mut visited_edges: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut new_tris = mesh.triangles.clone();
    let mut holes_filled = 0usize;
    let mut triangles_added = 0usize;
    let mut holes_refused = Vec::new();

    let mut starts: Vec<usize> = next_map.keys().copied().collect();
    starts.sort_unstable();
    for start in starts {
        let Some(targets) = next_map.get(&start) else {
            continue;
        };
        for &first_next in targets {
            if visited_edges.contains(&(start, first_next)) {
                continue;
            }
            if let Some(loop_verts) =
                trace_boundary_loop(start, first_next, &next_map, &mut visited_edges)
            {
                if loop_verts.len() > max_hole_edges {
                    continue;
                }
                match triangulate_boundary_loop(&mesh.vertices, &loop_verts) {
                    Ok(patch) => {
                        holes_filled += 1;
                        triangles_added += patch.len();
                        new_tris.extend(patch);
                    }
                    Err(cause) => holes_refused.push(cause),
                }
            }
        }
    }

    Ok(HoleFillReport {
        mesh: TriangleMesh {
            vertices: mesh.vertices.clone(),
            triangles: new_tris,
        },
        holes_filled,
        triangles_added,
        holes_refused,
    })
}

/// Apply shrinkage-free Taubin `(lambda, mu)` Laplacian smoothing to a triangle mesh.
///
/// Example: `let smooth = taubin_smooth_mesh(&mesh, 0.5, -0.53, 10, true)?;`
pub fn taubin_smooth_mesh(
    mesh: &TriangleMesh,
    lambda: f64,
    mu: f64,
    iterations: usize,
    lock_boundary: bool,
) -> Result<TriangleMesh, MeshError> {
    mesh.validate()?;
    if !lambda.is_finite() || !mu.is_finite() {
        return Err(MeshError::InvalidParameter(format!(
            "Taubin weights must be finite, got lambda={lambda}, mu={mu}"
        )));
    }
    let n = mesh.vertices.len();
    let neighbors = build_vertex_neighbors(n, &mesh.triangles);
    let locked = if lock_boundary {
        boundary_vertex_flags(n, &mesh.triangles)
    } else {
        vec![false; n]
    };
    let mut verts = mesh.vertices.clone();
    for _ in 0..iterations {
        verts = laplacian_step(&verts, &neighbors, &locked, lambda);
        verts = laplacian_step(&verts, &neighbors, &locked, mu);
    }
    Ok(TriangleMesh {
        vertices: verts,
        triangles: mesh.triangles.clone(),
    })
}

/// Decimate a triangle mesh by iteratively collapsing the shortest topology-preserving edge
/// until at most `target_triangles` remain (or no valid collapse exists).
///
/// Example: `let reduced = decimate_mesh_shortest_edge(&mesh, 100)?;`
pub fn decimate_mesh_shortest_edge(
    mesh: &TriangleMesh,
    target_triangles: usize,
) -> Result<TriangleMesh, MeshError> {
    mesh.validate()?;
    if mesh.triangles.len() > 10_000 && mesh.triangles.len() > target_triangles {
        return Ok(decimate_mesh_spatial_clustering(mesh, target_triangles));
    }
    let mut verts = mesh.vertices.clone();
    let mut tris: Vec<Option<[usize; 3]>> = mesh.triangles.iter().copied().map(Some).collect();
    let mut active = tris.len();

    while active > target_triangles {
        let Some((u, v, new_pos)) = find_best_collapsible_edge(&verts, &tris) else {
            break;
        };
        verts[u] = new_pos;
        for slot in &mut tris {
            let Some(mut tri) = *slot else {
                continue;
            };
            let has_u = tri.contains(&u);
            let has_v = tri.contains(&v);
            if has_u && has_v {
                *slot = None;
                active -= 1;
            } else if has_v {
                for vi in &mut tri {
                    if *vi == v {
                        *vi = u;
                    }
                }
                *slot = Some(tri);
            }
        }
    }

    Ok(compact_mesh(&verts, &tris))
}

fn grid_cell(p: [f64; 3], cell: f64) -> (i64, i64, i64) {
    (
        (p[0] / cell).floor() as i64,
        (p[1] / cell).floor() as i64,
        (p[2] / cell).floor() as i64,
    )
}

fn laplacian_step(
    verts: &[[f64; 3]],
    neighbors: &[Vec<usize>],
    locked: &[bool],
    weight: f64,
) -> Vec<[f64; 3]> {
    verts
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            if locked[i] || neighbors[i].is_empty() {
                return p;
            }
            let inv = 1.0 / (neighbors[i].len() as f64);
            let mut avg = [0.0; 3];
            for &nb in &neighbors[i] {
                avg = vec_add(avg, verts[nb]);
            }
            let avg = vec_scale(avg, inv);
            vec_add(p, vec_scale(vec_sub(avg, p), weight))
        })
        .collect()
}
