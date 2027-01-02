// SPDX-License-Identifier: GPL-2.0-only
//! Distances from places to the triangles of a mesh (#4405).
use super::TriangleMesh;
use crate::{
    kernel::box_tree::{BoxTree, ItemBox},
    vec3,
};

type Vec3 = [f64; 3];

/// The time of a comparison increases with this number of places.
const MOST_PLACES: usize = 30_000;

/// The distance from `at` to the nearest place of a triangle.
///
/// Example: `let gap = distance_to_triangle([a, b, c], [0.0, 0.0, 1.0]);`
pub(super) fn distance_to_triangle([a, b, c]: [Vec3; 3], at: Vec3) -> f64 {
    let normal = vec3::cross(vec3::sub(b, a), vec3::sub(c, a));
    let length = vec3::dot(normal, normal).sqrt();
    if is_over([a, b, c], at) {
        return (vec3::dot(vec3::sub(at, a), normal) / length).abs();
    }
    let sides = [[a, b], [b, c], [c, a]].map(|side| distance_to_side(side, at));
    sides.into_iter().fold(f64::INFINITY, f64::min)
}

/// Whether the line from `at` along the normal meets the triangle. A triangle without an area has no
/// normal.
pub(super) fn is_over([a, b, c]: [Vec3; 3], at: Vec3) -> bool {
    let normal = vec3::cross(vec3::sub(b, a), vec3::sub(c, a));
    let is_inside = |[from, to]: [Vec3; 2]| {
        let side = vec3::cross(vec3::sub(to, from), vec3::sub(at, from));
        vec3::dot(side, normal) >= 0.0
    };
    vec3::dot(normal, normal) > 0.0 && [[a, b], [b, c], [c, a]].into_iter().all(is_inside)
}

/// The place of a triangle that is nearest to `at`.
///
/// Example: `let foot = foot_on_triangle([a, b, c], [0.0, 0.0, 1.0]);`
pub(super) fn foot_on_triangle([a, b, c]: [Vec3; 3], at: Vec3) -> Vec3 {
    if is_over([a, b, c], at) {
        let normal = vec3::cross(vec3::sub(b, a), vec3::sub(c, a));
        let height = vec3::dot(vec3::sub(at, a), normal) / vec3::dot(normal, normal);
        return vec3::sub(at, vec3::scale(normal, height));
    }
    let feet = [[a, b], [b, c], [c, a]].map(|side| foot_on_side(side, at));
    let nearer = |one: Vec3, other: Vec3| match vec3::dist(at, other) < vec3::dist(at, one) {
        true => other,
        false => one,
    };
    feet.into_iter().fold(feet[0], nearer)
}

/// Example: `let gap = distance_to_side([start, end], at);`
pub(super) fn distance_to_side(side: [Vec3; 2], at: Vec3) -> f64 {
    vec3::dist(at, foot_on_side(side, at))
}

fn foot_on_side([start, end]: [Vec3; 2], at: Vec3) -> Vec3 {
    let along = vec3::sub(end, start);
    let share = vec3::dot(vec3::sub(at, start), along);
    let share = share / vec3::dot(along, along).max(f64::MIN_POSITIVE);
    vec3::add(start, vec3::scale(along, share.clamp(0.0, 1.0)))
}

/// The triangles of a mesh in a tree of their boxes, for the search of the nearest one.
pub(super) struct TriangleTree<'a> {
    mesh: &'a TriangleMesh,
    tree: BoxTree,
}

impl<'a> TriangleTree<'a> {
    /// Example: `let tree = TriangleTree::new(&mesh)?;`; a mesh without triangles gives `None`.
    pub(super) fn new(mesh: &'a TriangleMesh) -> Option<Self> {
        let corners = |it: &[usize; 3]| it.map(|at| mesh.vertices[at]);
        let boxes = mesh
            .triangles
            .iter()
            .map(|it| box_around(&corners(it), 0.0));
        let tree = BoxTree::new(boxes);
        (!mesh.triangles.is_empty()).then_some(Self { mesh, tree })
    }

    fn corners(&self, triangle: usize) -> [Vec3; 3] {
        self.mesh.triangles[triangle].map(|at| self.mesh.vertices[at])
    }

    /// The triangles whose box is not more than `margin` from the box around `places`, in the order
    /// of their numbers.
    pub(super) fn around(&self, places: &[Vec3], margin: f64) -> Vec<usize> {
        self.tree.touching(&box_around(places, margin))
    }

    /// The distance to the nearest triangle.
    pub(super) fn distance(&self, at: Vec3) -> f64 {
        self.find(at).map_or(f64::INFINITY, |(gap, _)| gap)
    }

    /// The number of the nearest triangle. From two at one distance it is the first one.
    pub(super) fn nearest(&self, at: Vec3) -> Option<usize> {
        self.find(at).map(|(_, triangle)| triangle)
    }

    fn find(&self, at: Vec3) -> Option<(f64, usize)> {
        let gap = |triangle| distance_to_triangle(self.corners(triangle), at);
        self.tree.nearest(at, gap)
    }
}

fn box_around(places: &[Vec3], margin: f64) -> ItemBox {
    let limit = |start: f64, pick: fn(f64, f64) -> f64, margin: f64| -> Vec3 {
        let part = |axis: usize| places.iter().map(|at| at[axis]).fold(start, pick);
        std::array::from_fn(|axis| part(axis) + margin)
    };
    ItemBox {
        low: limit(f64::MAX, f64::min, -margin),
        high: limit(f64::MIN, f64::max, margin),
    }
}

/// The largest distance between places of two meshes, in both directions. The places are the
/// vertices and the centres of the triangles, and a large mesh gives some of them.
///
/// Example: `let deviation = mesh_deviation(&before, &after);`
pub(crate) fn mesh_deviation(one: &TriangleMesh, other: &TriangleMesh) -> f64 {
    one_sided(one, other).max(one_sided(other, one))
}

/// The distance of each vertex of `from` from the mesh `to`.
///
/// Example: `let worst = vertex_gaps(&after, &before).into_iter().fold(0.0, f64::max);`
pub(crate) fn vertex_gaps(from: &TriangleMesh, to: &TriangleMesh) -> Vec<f64> {
    let tree = TriangleTree::new(to);
    let gap = |at: &Vec3| tree.as_ref().map_or(0.0, |tree| tree.distance(*at));
    from.vertices.iter().map(gap).collect()
}

fn one_sided(from: &TriangleMesh, to: &TriangleMesh) -> f64 {
    let Some(tree) = TriangleTree::new(to) else {
        return 0.0;
    };
    let centre = |corners: &[usize; 3]| {
        let [a, b, c] = corners.map(|at| from.vertices[at]);
        vec3::scale(vec3::add(vec3::add(a, b), c), 1.0 / 3.0)
    };
    let every = (from.vertices.len() + from.triangles.len())
        .div_ceil(MOST_PLACES)
        .max(1);
    let places = from.vertices.iter().copied();
    let places = places.chain(from.triangles.iter().map(centre));
    let gaps = places.step_by(every).map(|at| tree.distance(at));
    gaps.fold(0.0, f64::max)
}

#[cfg(test)]
#[path = "nearest_tests.rs"]
mod tests;
