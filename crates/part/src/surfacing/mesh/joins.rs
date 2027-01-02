// SPDX-License-Identifier: GPL-2.0-only
//! Meshes that become one mesh, and the borders of a mesh (#4405).

use super::{
    MeshError, TriangleMesh, canonical_edge,
    repair::{build_boundary_next_map, next_unvisited_loop, remap_non_degenerate_tris},
};
use crate::surfacing::primary_surfaces::{vec_add, vec_dist, vec_scale};
use std::collections::BTreeSet;

/// Two places on one border are the two sides of a gap when the way along the border is longer than
/// this number of times their distance. At a square corner the way is 1.4 times the distance.
const WAY_ROUND_A_GAP: f64 = 2.0;

/// One mesh with the triangles of each mesh in `meshes`.
///
/// Example: `let joined = joined_meshes(&[left, right]);`
pub(crate) fn joined_meshes(meshes: &[TriangleMesh]) -> TriangleMesh {
    let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
    for mesh in meshes {
        let first = vertices.len();
        vertices.extend(&mesh.vertices);
        triangles.extend(mesh.triangles.iter().map(|it| it.map(|at| first + at)));
    }
    TriangleMesh {
        vertices,
        triangles,
    }
}

/// The vertices of each closed border, in the order of the border.
///
/// Example: `assert_eq!(border_loops(&sheet)?.len(), 1);`
pub(crate) fn border_loops(mesh: &TriangleMesh) -> Result<Vec<Vec<usize>>, MeshError> {
    mesh.validate()?;
    let next_map = build_boundary_next_map(&mesh.triangles);
    let (mut visited, mut loops) = (BTreeSet::new(), Vec::new());
    let starts = next_map
        .iter()
        .flat_map(|(at, all)| all.iter().map(move |to| (*at, *to)));
    for (start, next) in starts {
        let border = next_unvisited_loop(start, next, &next_map, &mut visited);
        loops.extend(border);
    }
    let (found, all): (usize, _) = (loops.iter().map(Vec::len).sum(), visited.len());
    match found == all {
        true => Ok(loops),
        false => Err(MeshError::InvalidParameter(format!(
            "mesh border: expected closed borders that do not touch, got {found} of {all} edges in them"
        ))),
    }
}

/// A vertex of a border: its number, its border, and its place along the border in cm.
struct BorderVertex {
    vertex: usize,
    border: usize,
    along: f64,
    border_length: f64,
}

impl BorderVertex {
    /// Whether these two are on the two sides of a gap with the width `gap`.
    fn faces(&self, other: &Self, gap: f64) -> bool {
        let way = (self.along - other.along).abs();
        self.border != other.border || way.min(self.border_length - way) > WAY_ROUND_A_GAP * gap
    }
}

/// Close each gap of at most `tolerance` cm between borders. The two vertices that are nearest to
/// each other meet in the middle, and all other vertices stay.
///
/// Example: `let closed = stitch_borders(&mesh, 0.05)?;`
pub(crate) fn stitch_borders(
    mesh: &TriangleMesh,
    tolerance: f64,
) -> Result<TriangleMesh, MeshError> {
    stitch_loops(mesh, &border_loops(mesh)?, tolerance)
}

/// As [`stitch_borders`], but only the gaps in and between the borders `loops` close.
///
/// Example: `let closed = stitch_loops(&mesh, &border_loops(&mesh)?[..1], 0.05)?;`
pub(super) fn stitch_loops(
    mesh: &TriangleMesh,
    loops: &[Vec<usize>],
    tolerance: f64,
) -> Result<TriangleMesh, MeshError> {
    let places = border_places(mesh, loops);
    let partners = nearest_partners(mesh, &places, tolerance);
    let mut vertices = mesh.vertices.clone();
    let mut remap: Vec<usize> = (0..vertices.len()).collect();
    for (one, other) in mutual_pairs(&partners) {
        let [a, b] = [one, other].map(|at| places[at].vertex);
        vertices[a] = vec_scale(vec_add(mesh.vertices[a], mesh.vertices[b]), 0.5);
        remap[b] = a;
    }
    let stitched = TriangleMesh {
        vertices,
        triangles: remap_non_degenerate_tris(&mesh.triangles, &remap),
    };
    closed_more(mesh, stitched, tolerance)
}

/// The stitched mesh, when it has fewer open edges than before.
fn closed_more(
    before: &TriangleMesh,
    after: TriangleMesh,
    tolerance: f64,
) -> Result<TriangleMesh, MeshError> {
    match open_edges(&after) < open_edges(before) {
        true => Ok(after),
        false => Err(MeshError::InvalidParameter(format!(
            "mesh stitch: the seam stays open, expected a gap of at most {tolerance} cm"
        ))),
    }
}

fn open_edges(mesh: &TriangleMesh) -> usize {
    let mut open = BTreeSet::new();
    for &[a, b, c] in &mesh.triangles {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            let edge = canonical_edge(u, v);
            if !open.remove(&edge) {
                open.insert(edge);
            }
        }
    }
    open.len()
}

fn places_along(mesh: &TriangleMesh, border: usize, vertices: &[usize]) -> Vec<BorderVertex> {
    let next = vertices.iter().cycle().skip(1);
    let steps = vertices.iter().zip(next);
    let steps = steps.map(|(a, b)| vec_dist(mesh.vertices[*a], mesh.vertices[*b]));
    let steps: Vec<f64> = steps.collect();
    let border_length = steps.iter().sum();
    let mut along = 0.0;
    let place = |(&vertex, step): (&usize, f64)| {
        let at = along;
        along += step;
        BorderVertex {
            vertex,
            border,
            along: at,
            border_length,
        }
    };
    vertices.iter().zip(steps).map(place).collect()
}

/// The vertices of the borders, sorted by X.
fn border_places(mesh: &TriangleMesh, loops: &[Vec<usize>]) -> Vec<BorderVertex> {
    let places = loops.iter().enumerate();
    let places = places.flat_map(|(border, vertices)| places_along(mesh, border, vertices));
    let mut places: Vec<BorderVertex> = places.collect();
    let x = |it: &BorderVertex| mesh.vertices[it.vertex][0];
    places.sort_by(|a, b| x(a).total_cmp(&x(b)).then(a.vertex.cmp(&b.vertex)));
    places
}

/// For each place, the nearest place on the other side of a gap. Only the places with an X in the
/// tolerance are compared.
fn nearest_partners(
    mesh: &TriangleMesh,
    places: &[BorderVertex],
    tolerance: f64,
) -> Vec<Option<usize>> {
    let point = |at: usize| mesh.vertices[places[at].vertex];
    let mut best: Vec<Option<(f64, usize)>> = vec![None; places.len()];
    for one in 0..places.len() {
        let near = (one + 1..places.len())
            .take_while(|at| point(*at)[0] - point(one)[0] <= tolerance)
            .map(|at| (vec_dist(point(one), point(at)), at));
        let near =
            near.filter(|(gap, at)| *gap <= tolerance && places[one].faces(&places[*at], *gap));
        for (gap, other) in near {
            keep_nearer(&mut best[one], (gap, other));
            keep_nearer(&mut best[other], (gap, one));
        }
    }
    best.into_iter().map(|it| it.map(|(_, at)| at)).collect()
}

fn keep_nearer(best: &mut Option<(f64, usize)>, found: (f64, usize)) {
    if best.is_none_or(|(least, _)| found.0 < least) {
        *best = Some(found);
    }
}

fn mutual_pairs(partners: &[Option<usize>]) -> impl Iterator<Item = (usize, usize)> + '_ {
    let pairs = partners.iter().enumerate();
    let pairs = pairs.filter_map(|(one, other)| Some((one, (*other)?)));
    pairs.filter(|(one, other)| one < other && partners[*other] == Some(*one))
}

#[cfg(test)]
#[path = "joins_tests.rs"]
mod tests;
