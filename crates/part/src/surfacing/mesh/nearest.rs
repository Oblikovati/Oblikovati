// SPDX-License-Identifier: GPL-2.0-only
//! Distances from places to the triangles of a mesh (#4405).
use super::TriangleMesh;
use crate::vec3;
use std::collections::{BTreeSet, HashMap};

type Vec3 = [f64; 3];

/// The mean number of triangles that the search puts in one cell of its grid.
const TRIANGLES_PER_CELL: f64 = 2.0;
/// The largest number of cells along one axis.
const MAX_CELLS: f64 = 512.0;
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

/// The triangles of a mesh by the cell of a grid, for the search of the nearest one.
pub(super) struct TriangleGrid<'a> {
    mesh: &'a TriangleMesh,
    low: Vec3,
    cell: f64,
    /// The largest number of a cell on each axis.
    last: [i64; 3],
    /// Nothing reads the order of the map.
    cells: HashMap<[i64; 3], Vec<usize>>,
}

impl<'a> TriangleGrid<'a> {
    /// Example: `let grid = TriangleGrid::new(&mesh)?;`; a mesh without vertices gives `None`.
    pub(super) fn new(mesh: &'a TriangleMesh) -> Option<Self> {
        let (low, high) = mesh.bounding_box()?;
        let size = vec3::sub(high, low);
        let largest = size.into_iter().fold(0.0, f64::max);
        let per_cell =
            TRIANGLES_PER_CELL * mesh.surface_area() / mesh.triangles.len().max(1) as f64;
        let cell = per_cell.sqrt().max(largest / MAX_CELLS);
        let cell = if cell > 0.0 { cell } else { 1.0 };
        let mut grid = Self {
            mesh,
            low,
            cell,
            last: size.map(|part| (part / cell).floor() as i64),
            cells: HashMap::new(),
        };
        (0..mesh.triangles.len()).for_each(|index| grid.insert(index));
        Some(grid)
    }

    fn corners(&self, triangle: usize) -> [Vec3; 3] {
        self.mesh.triangles[triangle].map(|at| self.mesh.vertices[at])
    }

    fn cell_of(&self, at: Vec3) -> [i64; 3] {
        let part = |axis: usize| ((at[axis] - self.low[axis]) / self.cell).floor() as i64;
        std::array::from_fn(|axis| part(axis).clamp(0, self.last[axis]))
    }

    /// The first and the last cell of the box around these places.
    fn cells_of(&self, places: &[Vec3]) -> [[i64; 3]; 2] {
        let limit = |start: f64, pick: fn(f64, f64) -> f64| -> Vec3 {
            std::array::from_fn(|axis| places.iter().map(|at| at[axis]).fold(start, pick))
        };
        let (low, high) = (limit(f64::MAX, f64::min), limit(f64::MIN, f64::max));
        [self.cell_of(low), self.cell_of(high)]
    }

    /// The triangles in the cells of the box around `places`, in the order of their numbers.
    pub(super) fn around(&self, places: &[Vec3]) -> BTreeSet<usize> {
        let [first, last] = self.cells_of(places);
        let found = cells_between(first, last).filter_map(|cell| self.cells.get(&cell));
        found.flatten().copied().collect()
    }

    fn insert(&mut self, triangle: usize) {
        let [first, last] = self.cells_of(&self.corners(triangle));
        for cell in cells_between(first, last) {
            self.cells.entry(cell).or_default().push(triangle);
        }
    }

    /// The distance to the nearest triangle. The search goes out from the cell of `at`, and it ends
    /// when the cells that are left are farther away than the triangle that it has.
    pub(super) fn distance(&self, at: Vec3) -> f64 {
        self.find(at).0
    }

    /// The number of the nearest triangle. From two at one distance it is the first one.
    pub(super) fn nearest(&self, at: Vec3) -> Option<usize> {
        let (gap, triangle) = self.find(at);
        gap.is_finite().then_some(triangle)
    }

    fn find(&self, at: Vec3) -> (f64, usize) {
        let middle = self.cell_of(at);
        let steps = self.last.into_iter().max().unwrap_or(0) + 1;
        let gap = |triangle| (distance_to_triangle(self.corners(triangle), at), triangle);
        let first = |one: (f64, usize), other: (f64, usize)| match one <= other {
            true => one,
            false => other,
        };
        let mut nearest = (f64::INFINITY, usize::MAX);
        for step in 0..=steps {
            nearest = self.ring(middle, step).map(gap).fold(nearest, first);
            if nearest.0 <= self.cell * step as f64 || nearest.0 < self.clear_gap(middle, at, step)
            {
                break;
            }
        }
        nearest
    }

    /// The distance from `at` to the cells that are more than `step` cells from `middle`. Most places
    /// of two similar meshes are nearer to a triangle than to the side of their cell, thus one cell
    /// is sufficient for them. That makes the comparison of a million triangles 10 times shorter.
    fn clear_gap(&self, middle: [i64; 3], at: Vec3, step: i64) -> f64 {
        let sides = (0..3).flat_map(|axis| {
            let (first, last) = (middle[axis] - step, middle[axis] + step);
            let place = at[axis] - self.low[axis];
            let before = (first > 0).then_some(place - self.cell * first as f64);
            let after = self.cell * (last + 1) as f64 - place;
            [before, (last < self.last[axis]).then_some(after)]
        });
        sides.flatten().fold(f64::INFINITY, f64::min)
    }

    /// The triangles in the cells that are `step` cells from `middle`.
    fn ring(&self, middle: [i64; 3], step: i64) -> impl Iterator<Item = usize> + '_ {
        let first = std::array::from_fn(|axis| (middle[axis] - step).max(0));
        let last = std::array::from_fn(|axis| (middle[axis] + step).min(self.last[axis]));
        let is_on_ring =
            move |cell: &[i64; 3]| (0..3).any(|axis| (cell[axis] - middle[axis]).abs() == step);
        let cells = cells_between(first, last).filter(is_on_ring);
        let found = cells.filter_map(|cell| self.cells.get(&cell));
        found.flatten().copied()
    }
}

fn cells_between(first: [i64; 3], last: [i64; 3]) -> impl Iterator<Item = [i64; 3]> {
    (first[0]..=last[0]).flat_map(move |x| {
        (first[1]..=last[1]).flat_map(move |y| (first[2]..=last[2]).map(move |z| [x, y, z]))
    })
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
    let grid = TriangleGrid::new(to);
    let gap = |at: &Vec3| grid.as_ref().map_or(0.0, |grid| grid.distance(*at));
    from.vertices.iter().map(gap).collect()
}

fn one_sided(from: &TriangleMesh, to: &TriangleMesh) -> f64 {
    let Some(grid) = TriangleGrid::new(to) else {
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
    let gaps = places.step_by(every).map(|at| grid.distance(at));
    gaps.fold(0.0, f64::max)
}

#[cfg(test)]
#[path = "nearest_tests.rs"]
mod tests;
