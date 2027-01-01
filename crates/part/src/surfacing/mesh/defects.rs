// SPDX-License-Identifier: GPL-2.0-only
//! The problems of a mesh that Mesh Repair reports (#4405).
use super::{
    TriangleMesh,
    crossings::crossing_places,
    shells::{Groups, Sides, sides},
};
use crate::vec3;
use std::collections::BTreeMap;

type Vec3 = [f64; 3];

/// A triangle with a smaller area has no direction: 1e-8 square millimetres.
const LEAST_AREA_CM2: f64 = 1.0e-10; // tol:mesh-area — smallest area of a triangle
/// A longer and thinner triangle has no reliable normal.
const MOST_ASPECT: f64 = 1.0e4;
/// The normals of two triangles that are folded over each other make more than 170 degrees.
const FOLDED_DEGREES: f64 = 170.0;

/// The number of each problem in a mesh.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MeshDefects {
    pub(crate) degenerate_triangles: usize,
    pub(crate) non_manifold_edges: usize,
    pub(crate) non_manifold_vertices: usize,
    /// Edges whose two triangles have opposite orientations.
    pub(crate) turned_edges: usize,
    pub(crate) folded_edges: usize,
    /// `None` when the search is off.
    pub(crate) crossing_triangles: Option<usize>,
}

impl MeshDefects {
    /// Find the problems of a mesh that has one vertex for each place.
    ///
    /// Example: `let found = MeshDefects::of(&mesh, false);`
    pub(crate) fn of(mesh: &TriangleMesh, finds_crossings: bool) -> Self {
        let places = defect_places(mesh, finds_crossings);
        let count = |kind: MeshDefect| places.iter().filter(|(own, _)| *own == kind).count();
        Self {
            degenerate_triangles: count(MeshDefect::Degenerate),
            non_manifold_edges: count(MeshDefect::NonManifoldEdge),
            non_manifold_vertices: count(MeshDefect::NonManifoldVertex),
            turned_edges: count(MeshDefect::TurnedEdge),
            folded_edges: count(MeshDefect::FoldedEdge),
            crossing_triangles: finds_crossings.then(|| count(MeshDefect::Crossing)),
        }
    }
}

/// A kind of problem in a mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MeshDefect {
    Degenerate,
    NonManifoldEdge,
    NonManifoldVertex,
    TurnedEdge,
    FoldedEdge,
    Crossing,
}

impl MeshDefect {
    /// The text for the user; example: `MeshDefect::FoldedEdge.name()` is "Folded edge".
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Degenerate => "Degenerate triangle",
            Self::NonManifoldEdge => "Non-manifold edge",
            Self::NonManifoldVertex => "Non-manifold vertex",
            Self::TurnedEdge => "Turned edge",
            Self::FoldedEdge => "Folded edge",
            Self::Crossing => "Crossing triangles",
        }
    }
}

/// The place of each problem: the centre of a triangle, the middle of an edge, a vertex, or the
/// middle of the line in which two triangles cross.
///
/// Example: `let marks = defect_places(&mesh, false);`
pub(crate) fn defect_places(mesh: &TriangleMesh, finds_crossings: bool) -> Vec<(MeshDefect, Vec3)> {
    let sides = sides(&mesh.triangles);
    let triangles = mesh.triangles.iter().filter(|it| is_degenerate(mesh, **it));
    let triangles = triangles.map(|it| (MeshDefect::Degenerate, middle(&corners(mesh, *it))));
    let edges = sides.iter().flat_map(|((a, b), at)| {
        let place = middle(&[mesh.vertices[*a], mesh.vertices[*b]]);
        edge_defects(mesh, (*a, *b), at).map(move |kind| (kind, place))
    });
    let mut places: Vec<_> = triangles.chain(edges).collect();
    let fans = fans(mesh, &sides);
    let vertices = fans.iter().filter(|(_, fans)| fans.len() > 1);
    places.extend(vertices.map(|(at, _)| (MeshDefect::NonManifoldVertex, mesh.vertices[*at])));
    if finds_crossings {
        let crossings = crossing_places(mesh).into_iter();
        places.extend(crossings.map(|at| (MeshDefect::Crossing, at)));
    }
    places
}

fn edge_defects(
    mesh: &TriangleMesh,
    side: (usize, usize),
    at: &[usize],
) -> impl Iterator<Item = MeshDefect> + use<> {
    let is_pair = at.len() == 2;
    let found = [
        (at.len() > 2, MeshDefect::NonManifoldEdge),
        (is_pair && is_turned(mesh, side, at), MeshDefect::TurnedEdge),
        (has_fold(mesh, side, at), MeshDefect::FoldedEdge),
    ];
    found
        .into_iter()
        .filter_map(|(is_found, kind)| is_found.then_some(kind))
}

fn middle(places: &[Vec3]) -> Vec3 {
    let sum = places.iter().fold([0.0; 3], |sum, at| vec3::add(sum, *at));
    vec3::scale(sum, 1.0 / places.len() as f64)
}

pub(super) fn corners(mesh: &TriangleMesh, triangle: [usize; 3]) -> [Vec3; 3] {
    triangle.map(|at| mesh.vertices[at])
}

pub(super) fn is_degenerate(mesh: &TriangleMesh, triangle: [usize; 3]) -> bool {
    let [a, b, c] = corners(mesh, triangle);
    let normal = vec3::cross(vec3::sub(b, a), vec3::sub(c, a));
    let twice_area = vec3::dot(normal, normal).sqrt();
    let lengths = [[a, b], [b, c], [c, a]].map(|[from, to]| vec3::dist(from, to));
    let longest = lengths.into_iter().fold(0.0, f64::max);
    twice_area < 2.0 * LEAST_AREA_CM2 || longest * longest > MOST_ASPECT * twice_area
}

/// Whether the triangle goes from `from` to `to`, and not from `to` to `from`.
pub(super) fn goes_along([a, b, c]: [usize; 3], (from, to): (usize, usize)) -> bool {
    [(a, b), (b, c), (c, a)].contains(&(from, to))
}

/// Two triangles with the same orientation use their common side in opposite directions.
pub(super) fn is_turned(mesh: &TriangleMesh, side: (usize, usize), at: &[usize]) -> bool {
    goes_along(mesh.triangles[at[0]], side) == goes_along(mesh.triangles[at[1]], side)
}

/// The direction in a triangle that goes away from one of its sides, at a right angle to it.
pub(super) fn away(mesh: &TriangleMesh, triangle: usize, (from, to): (usize, usize)) -> Vec3 {
    let apex = mesh.triangles[triangle].into_iter();
    let apex = apex.clone().find(|at| *at != from && *at != to);
    let start = mesh.vertices[from];
    let along = vec3::sub(mesh.vertices[to], start);
    let off = vec3::sub(mesh.vertices[apex.unwrap_or(from)], start);
    let share = vec3::dot(off, along) / vec3::dot(along, along).max(f64::MIN_POSITIVE);
    let off = vec3::sub(off, vec3::scale(along, share));
    let length = vec3::dot(off, off).sqrt().max(f64::MIN_POSITIVE);
    vec3::scale(off, 1.0 / length)
}

/// Two flat neighbours go away from their side in opposite directions, and folded ones in the same.
pub(super) fn is_folded(mesh: &TriangleMesh, side: (usize, usize), at: &[usize]) -> bool {
    let [one, other] = [at[0], at[1]].map(|triangle| away(mesh, triangle, side));
    vec3::dot(one, other) > -FOLDED_DEGREES.to_radians().cos()
}

/// Whether two of the triangles at a side are folded over each other. A third triangle there does not
/// hide the fold.
fn has_fold(mesh: &TriangleMesh, side: (usize, usize), at: &[usize]) -> bool {
    let all = at.iter().enumerate();
    let mut pairs = all.flat_map(|(index, one)| at[index + 1..].iter().map(move |it| [*one, *it]));
    pairs.any(|pair| is_folded(mesh, side, &pair))
}

/// The fans of triangles at each vertex. Triangles of one fan are connected through sides at the
/// vertex, and a vertex of a manifold mesh has one fan.
pub(super) fn fans(mesh: &TriangleMesh, sides: &Sides) -> BTreeMap<usize, Vec<Vec<usize>>> {
    let corner = |triangle: usize, vertex: usize| {
        let place = mesh.triangles[triangle].iter().position(|at| *at == vertex);
        3 * triangle + place.unwrap_or(0)
    };
    let mut groups = Groups::new(3 * mesh.triangles.len());
    for ((from, to), at) in sides {
        for pair in at.windows(2) {
            for vertex in [*from, *to] {
                groups.join(corner(pair[0], vertex), corner(pair[1], vertex));
            }
        }
    }
    fans_of(mesh, groups)
}

fn fans_of(mesh: &TriangleMesh, mut groups: Groups) -> BTreeMap<usize, Vec<Vec<usize>>> {
    let mut by_group: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (index, vertex) in mesh.triangles.iter().flatten().enumerate() {
        let key = (*vertex, groups.first(index));
        by_group.entry(key).or_default().push(index / 3);
    }
    let mut fans: BTreeMap<usize, Vec<Vec<usize>>> = BTreeMap::new();
    for ((vertex, _), fan) in by_group {
        fans.entry(vertex).or_default().push(fan);
    }
    fans
}

#[cfg(test)]
#[path = "defects_tests.rs"]
mod tests;
