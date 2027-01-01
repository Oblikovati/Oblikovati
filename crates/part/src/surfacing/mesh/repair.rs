// SPDX-License-Identifier: GPL-2.0-only
//! Scan mesh repair, hole filling, Taubin smoothing, shortest-edge decimation,
//! and planar cross-section slicing (Milestone M49 P4, #4258).

use super::{
    MeshError, canonical_edge,
    decimate_large::decimate_mesh_spatial_clustering,
    hole_patch::{HolePatch, PatchShape, Surroundings},
    io::TriangleMesh,
    repair_helpers::{
        boundary_vertex_flags, build_vertex_neighbors, compact_mesh, count_undirected_edges,
        find_best_collapsible_edge, trace_boundary_loop,
    },
};
use crate::surfacing::primary_surfaces::{vec_add, vec_dist, vec_scale, vec_sub};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The welded vertices by cell. Nothing reads the order of the map.
type WeldGrid = HashMap<(i64, i64, i64), Vec<usize>>;

/// Side of a cell in weld tolerances. A cell that is much larger than the tolerance keeps the
/// search in one cell for most vertices; with a side of one tolerance it read 27 (#4405).
const WELD_CELL_TOLERANCES: f64 = 64.0;

/// The part of a cell between a round coordinate and the border of its cell. Without it each vertex
/// of a flat mesh at zero was on a border, and its search read two to eight cells (#4405).
const WELD_CELL_SHIFT: f64 = 0.37;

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
pub fn weld_duplicate_vertices(mesh: &TriangleMesh, tol: f64) -> Result<TriangleMesh, MeshError> {
    mesh.validate()?;
    if !tol.is_finite() || tol < 0.0 {
        return Err(MeshError::InvalidParameter(format!(
            "weld tolerance must be finite and >= 0, got {tol}"
        )));
    }
    let (remap, new_verts) = welded_places(&mesh.vertices, tol);
    let triangles = remap_non_degenerate_tris(&mesh.triangles, &remap);
    Ok(TriangleMesh {
        vertices: new_verts,
        triangles,
    })
}

/// The number of each place after the places within `tol` became one, and the places that stay.
///
/// Example: `let (numbers, places) = welded_places(&ends, 1.0e-6);`
pub(super) fn welded_places(places: &[[f64; 3]], tol: f64) -> (Vec<usize>, Vec<[f64; 3]>) {
    let cell = WELD_CELL_TOLERANCES * tol.max(crate::tolerances::SINGULARITY_TOL);
    let (mut grid, mut kept) = (HashMap::new(), Vec::new());
    let numbers = places.iter();
    let numbers = numbers.map(|&at| weld_or_insert_vertex(at, (cell, tol), &mut grid, &mut kept));
    (numbers.collect(), kept)
}

fn weld_or_insert_vertex(
    p: [f64; 3],
    (cell, tol): (f64, f64),
    grid: &mut WeldGrid,
    new_verts: &mut Vec<[f64; 3]>,
) -> usize {
    if let Some(rep) = find_weld_match(p, (cell, tol), grid, new_verts) {
        return rep;
    }
    let idx = new_verts.len();
    new_verts.push(p);
    grid.entry(grid_cell(p, cell)).or_default().push(idx);
    idx
}

/// The first vertex within `tol` of `p`. Only the cells that the tolerance reaches are read.
fn find_weld_match(
    p: [f64; 3],
    (cell, tol): (f64, f64),
    grid: &WeldGrid,
    verts: &[[f64; 3]],
) -> Option<usize> {
    let low = grid_cell(p.map(|part| part - tol), cell);
    let high = grid_cell(p.map(|part| part + tol), cell);
    let is_near = |found: &&usize| vec_dist(p, verts[**found]) <= tol;
    if low == high {
        return grid.get(&low)?.iter().find(is_near).copied();
    }
    (low.0..=high.0)
        .flat_map(|x| (low.1..=high.1).flat_map(move |y| (low.2..=high.2).map(move |z| (x, y, z))))
        .filter_map(|k| grid.get(&k))
        .flatten()
        .find(is_near)
        .copied()
}

pub(super) fn remap_non_degenerate_tris(
    triangles: &[[usize; 3]],
    remap: &[usize],
) -> Vec<[usize; 3]> {
    triangles
        .iter()
        .filter_map(|&[a, b, c]| {
            let (na, nb, nc) = (remap[a], remap[b], remap[c]);
            (na != nb && nb != nc && nc != na).then_some([na, nb, nc])
        })
        .collect()
}

/// Detect closed open-boundary loops with at most `max_hole_edges` border edges and
/// close each qualifying hole with triangles. The patch of a hole in a smooth region continues the
/// region. The outer border of a sheet stays open, and the report has the reason.
///
/// Example: `let report = fill_boundary_holes(&mesh, 150, PatchShape::Flat)?;`
pub(crate) fn fill_boundary_holes(
    mesh: &TriangleMesh,
    max_hole_edges: usize,
    shape: PatchShape,
) -> Result<HoleFillReport, MeshError> {
    fill_holes_with_edges(mesh, max_hole_edges, shape, f64::INFINITY)
}

/// As `fill_boundary_holes`, and the edges in a patch are not much longer than `longest` cm.
///
/// Example: `let report = fill_holes_with_edges(&mesh, 150, PatchShape::Faired, 0.5)?;`
pub(super) fn fill_holes_with_edges(
    mesh: &TriangleMesh,
    max_hole_edges: usize,
    shape: PatchShape,
    longest: f64,
) -> Result<HoleFillReport, MeshError> {
    mesh.validate()?;
    let next_map = build_boundary_next_map(&mesh.triangles);
    let around = Surroundings::new(&mesh.vertices, &mesh.triangles);
    let (mut visited, mut state) = (BTreeSet::new(), HoleFillState::new(mesh));
    let starts = next_map.iter();
    for (start, next) in starts.flat_map(|(start, ends)| ends.iter().map(|end| (*start, *end))) {
        let border = next_unvisited_loop(start, next, &next_map, &mut visited, max_hole_edges);
        if let Some(border) = border {
            state.apply(around.patch(&border, state.vertices.len(), (shape, longest)));
        }
    }
    Ok(state.into_report())
}

struct HoleFillState {
    vertices: Vec<[f64; 3]>,
    triangles: Vec<[usize; 3]>,
    holes_filled: usize,
    triangles_added: usize,
    holes_refused: Vec<String>,
}

impl HoleFillState {
    fn new(mesh: &TriangleMesh) -> Self {
        Self {
            vertices: mesh.vertices.clone(),
            triangles: mesh.triangles.clone(),
            holes_filled: 0,
            triangles_added: 0,
            holes_refused: Vec::new(),
        }
    }

    fn apply(&mut self, patch: Result<HolePatch, String>) {
        match patch {
            Ok(patch) => {
                self.holes_filled += 1;
                self.triangles_added += patch.triangles.len();
                self.vertices.extend(patch.points);
                self.triangles.extend(patch.triangles);
            }
            Err(cause) => self.holes_refused.push(cause),
        }
    }

    fn into_report(self) -> HoleFillReport {
        HoleFillReport {
            mesh: TriangleMesh {
                vertices: self.vertices,
                triangles: self.triangles,
            },
            holes_filled: self.holes_filled,
            triangles_added: self.triangles_added,
            holes_refused: self.holes_refused,
        }
    }
}

pub(super) fn build_boundary_next_map(triangles: &[[usize; 3]]) -> BTreeMap<usize, Vec<usize>> {
    let edge_counts = count_undirected_edges(triangles);
    let mut next_map: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &[a, b, c] in triangles {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            if edge_counts.get(&canonical_edge(u, v)) == Some(&1) {
                next_map.entry(v).or_default().push(u);
            }
        }
    }
    next_map
}

pub(super) fn next_unvisited_loop(
    start: usize,
    first_next: usize,
    next_map: &BTreeMap<usize, Vec<usize>>,
    visited: &mut BTreeSet<(usize, usize)>,
    max_hole_edges: usize,
) -> Option<Vec<usize>> {
    if visited.contains(&(start, first_next)) {
        return None;
    }
    trace_boundary_loop(start, first_next, next_map, visited).filter(|l| l.len() <= max_hole_edges)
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
    let verts = run_taubin_iterations(mesh, (lambda, mu), iterations, lock_boundary);
    Ok(TriangleMesh {
        vertices: verts,
        triangles: mesh.triangles.clone(),
    })
}

fn run_taubin_iterations(
    mesh: &TriangleMesh,
    (lambda, mu): (f64, f64),
    iterations: usize,
    lock_boundary: bool,
) -> Vec<[f64; 3]> {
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
    verts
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
        active -= collapse_edge_in_tris(&mut tris, u, v);
    }
    Ok(compact_mesh(&verts, &tris))
}

fn collapse_edge_in_tris(tris: &mut [Option<[usize; 3]>], u: usize, v: usize) -> usize {
    let mut removed = 0;
    for slot in tris {
        let Some(mut tri) = *slot else { continue };
        let (has_u, has_v) = (tri.contains(&u), tri.contains(&v));
        if has_u && has_v {
            *slot = None;
            removed += 1;
        } else if has_v {
            for vi in &mut tri {
                if *vi == v {
                    *vi = u;
                }
            }
            *slot = Some(tri);
        }
    }
    removed
}

fn grid_cell(p: [f64; 3], cell: f64) -> (i64, i64, i64) {
    let place = |part: f64| (part / cell + WELD_CELL_SHIFT).floor() as i64;
    (place(p[0]), place(p[1]), place(p[2]))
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
        .map(|(i, &p)| smooth_single_vertex(p, verts, &neighbors[i], locked[i], weight))
        .collect()
}

fn smooth_single_vertex(
    p: [f64; 3],
    verts: &[[f64; 3]],
    nbs: &[usize],
    locked: bool,
    weight: f64,
) -> [f64; 3] {
    if locked || nbs.is_empty() {
        return p;
    }
    let sum = nbs
        .iter()
        .fold([0.0; 3], |acc, &nb| vec_add(acc, verts[nb]));
    let avg = vec_scale(sum, 1.0 / nbs.len() as f64);
    vec_add(p, vec_scale(vec_sub(avg, p), weight))
}
