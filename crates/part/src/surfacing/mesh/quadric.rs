// SPDX-License-Identifier: GPL-2.0-only
//! Reduction of a mesh that keeps its shape (#4405): the edge with the smallest error collapses first.
//! Method: M. Garland and P. S. Heckbert, "Surface simplification using quadric error metrics",
//! SIGGRAPH 1997. The border has planes of its own, thus it stays.
use super::{
    MeshError, TriangleMesh, decimate_large::decimate_mesh_spatial_clustering,
    nearest::mesh_deviation, repair_helpers::compact_mesh, shells::sides,
};
use crate::{tolerances::ULTRA_FINE_TOL, vec3};
use std::{cmp::Reverse, collections::BinaryHeap};

type Vec3 = [f64; 3];

/// A larger mesh is made coarse first, because the exact order of its edges takes too long.
const EXACT_TRIANGLES: usize = 40_000;
/// The error of a place is a sum for many planes, thus it is larger than the distance. The first
/// try permits more than the limit, and each next try permits half as much.
const FIRST_TRY: f64 = 4.0;
const MOST_TRIES: usize = 7;
/// The part of the square of the length that decides between edges without an error. Without it, a
/// flat region gets long and thin triangles.
const LENGTH_PART: f64 = 1.0e-9;

/// The sum of the squares of the distances to planes, as the upper half of a 4 x 4 matrix.
#[derive(Clone, Copy, Default)]
struct Quadric([f64; 10]);

impl Quadric {
    fn of_plane(normal: Vec3, at: Vec3) -> Self {
        let [a, b, c] = normal;
        let d = -vec3::dot(normal, at);
        Self([
            a * a,
            a * b,
            a * c,
            a * d,
            b * b,
            b * c,
            b * d,
            c * c,
            c * d,
            d * d,
        ])
    }

    fn with(self, other: Self) -> Self {
        Self(std::array::from_fn(|at| self.0[at] + other.0[at]))
    }

    fn error(&self, [x, y, z]: Vec3) -> f64 {
        let [aa, ab, ac, ad, bb, bc, bd, cc, cd, dd] = self.0;
        let squares = aa * x * x + bb * y * y + cc * z * z;
        let mixed = ab * x * y + ac * x * z + bc * y * z + ad * x + bd * y + cd * z;
        (squares + 2.0 * mixed + dd).max(0.0)
    }

    /// The place with the smallest error; `None` when a line or a plane of places has it.
    fn best_place(&self) -> Option<Vec3> {
        let [aa, ab, ac, ad, bb, bc, bd, cc, cd, _] = self.0;
        let rows = [[aa, ab, ac], [ab, bb, bc], [ac, bc, cc]];
        let size = aa + bb + cc;
        let determinant = vec3::dot(rows[0], vec3::cross(rows[1], rows[2]));
        if determinant <= FLAT_PART * size * size * size {
            return None;
        }
        let right = [-ad, -bd, -cd];
        let columns = [
            vec3::cross(rows[1], rows[2]),
            vec3::cross(rows[2], rows[0]),
            vec3::cross(rows[0], rows[1]),
        ];
        let place = (0..3).fold([0.0; 3], |sum, at| {
            vec3::add(sum, vec3::scale(columns[at], right[at]))
        });
        Some(vec3::scale(place, 1.0 / determinant))
    }
}

/// Below this part of the largest possible determinant the planes are almost parallel to a line.
const FLAT_PART: f64 = 1.0e-6;

/// An edge that can collapse, in the order of its error.
struct Collapse {
    order: f64,
    edge: [usize; 2],
    ages: [u32; 2],
    place: Vec3,
}

impl PartialEq for Collapse {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Collapse {}

impl PartialOrd for Collapse {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Collapse {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let order = self.order.total_cmp(&other.order);
        order.then(self.edge.cmp(&other.edge))
    }
}

struct Reduction {
    vertices: Vec<Vec3>,
    triangles: Vec<Option<[usize; 3]>>,
    /// The triangles at each vertex, and some that are gone.
    at_vertex: Vec<Vec<usize>>,
    quadrics: Vec<Quadric>,
    /// A change of a vertex makes the waiting edges there invalid.
    ages: Vec<u32>,
    is_border: Vec<bool>,
    waiting: BinaryHeap<Reverse<Collapse>>,
    /// The square of the largest permitted distance.
    limit: f64,
}

impl Reduction {
    fn new(mesh: &TriangleMesh, limit: f64) -> Self {
        let count = mesh.vertices.len();
        let mut at_vertex = vec![Vec::new(); count];
        for (index, corners) in mesh.triangles.iter().enumerate() {
            corners.iter().for_each(|at| at_vertex[*at].push(index));
        }
        let mut reduction = Self {
            vertices: mesh.vertices.clone(),
            triangles: mesh.triangles.iter().copied().map(Some).collect(),
            at_vertex,
            quadrics: vec![Quadric::default(); count],
            ages: vec![0; count],
            is_border: vec![false; count],
            waiting: BinaryHeap::new(),
            limit: limit * limit,
        };
        reduction.add_planes(mesh);
        reduction
    }

    fn normal(&self, [a, b, c]: [usize; 3]) -> Option<Vec3> {
        let [a, b, c] = [a, b, c].map(|at| self.vertices[at]);
        let normal = vec3::cross(vec3::sub(b, a), vec3::sub(c, a));
        vec3::normalize(normal, ULTRA_FINE_TOL)
    }

    fn add_plane(&mut self, normal: Vec3, corners: &[usize]) {
        let plane = Quadric::of_plane(normal, self.vertices[corners[0]]);
        for at in corners {
            self.quadrics[*at] = self.quadrics[*at].with(plane);
        }
    }

    /// The planes of the triangles, and at each edge of the border one at a right angle to them.
    fn add_planes(&mut self, mesh: &TriangleMesh) {
        for corners in &mesh.triangles {
            if let Some(normal) = self.normal(*corners) {
                self.add_plane(normal, corners);
            }
        }
        let sides = sides(&mesh.triangles);
        for ((from, to), at) in &sides {
            if at.len() != 2 {
                self.is_border[*from] = true;
                self.is_border[*to] = true;
                self.add_border_plane([*from, *to], mesh.triangles[at[0]]);
            }
        }
        sides.keys().for_each(|(from, to)| self.offer([*from, *to]));
    }

    fn add_border_plane(&mut self, [from, to]: [usize; 2], triangle: [usize; 3]) {
        let along = vec3::sub(self.vertices[to], self.vertices[from]);
        let across = self
            .normal(triangle)
            .map(|normal| vec3::cross(along, normal));
        if let Some(normal) = across.and_then(|it| vec3::normalize(it, ULTRA_FINE_TOL)) {
            self.add_plane(normal, &[from, to]);
        }
    }

    /// The best place for one vertex in place of the two of an edge. A vertex of the border stays
    /// on the border.
    fn place_for(&self, [a, b]: [usize; 2]) -> (Vec3, f64) {
        let sum = self.quadrics[a].with(self.quadrics[b]);
        let [start, end] = [a, b].map(|at| self.vertices[at]);
        let ends = match (self.is_border[a], self.is_border[b]) {
            (true, false) => vec![start],
            (false, true) => vec![end],
            _ => vec![vec3::scale(vec3::add(start, end), 0.5), start, end],
        };
        let is_free = self.is_border[a] == self.is_border[b];
        let reach = vec3::dist(start, end);
        let best = sum
            .best_place()
            .filter(|it| is_free && vec3::dist(*it, start) <= reach);
        let places = best.into_iter().chain(ends).map(|at| (at, sum.error(at)));
        let first = (start, f64::INFINITY);
        places.fold(first, |least, it| if it.1 < least.1 { it } else { least })
    }

    /// Put an edge in the queue, when its error is below the limit.
    fn offer(&mut self, edge: [usize; 2]) {
        let (place, error) = self.place_for(edge);
        if error > self.limit {
            return;
        }
        let [a, b] = edge.map(|at| self.vertices[at]);
        self.waiting.push(Reverse(Collapse {
            order: error + LENGTH_PART * vec3::dist_sq(a, b),
            edge,
            ages: edge.map(|at| self.ages[at]),
            place,
        }));
    }

    fn triangles_at(&self, vertex: usize) -> impl Iterator<Item = (usize, [usize; 3])> + '_ {
        let all = self.at_vertex[vertex].iter();
        all.filter_map(|index| Some((*index, self.triangles[*index]?)))
    }

    fn neighbours(&self, vertex: usize) -> Vec<usize> {
        let all = self.triangles_at(vertex).flat_map(|(_, corners)| corners);
        let mut found: Vec<usize> = all.filter(|at| *at != vertex).collect();
        found.sort_unstable();
        found.dedup();
        found
    }

    /// The collapse keeps the surface a surface, and it turns no triangle over.
    fn is_permitted(&self, [a, b]: [usize; 2], place: Vec3) -> bool {
        let common = self
            .triangles_at(a)
            .filter(|(_, it)| it.contains(&b))
            .count();
        if common == 0 || (common == 2 && self.is_border[a] && self.is_border[b]) {
            return false;
        }
        let others = self.neighbours(b);
        let shared = self.neighbours(a).into_iter();
        let shared = shared.filter(|at| others.binary_search(at).is_ok());
        shared.count() == common
            && self.keeps_sides([a, b], place)
            && self.keeps_sides([b, a], place)
    }

    fn keeps_sides(&self, [moved, other]: [usize; 2], place: Vec3) -> bool {
        let mut stay = self
            .triangles_at(moved)
            .filter(|(_, it)| !it.contains(&other));
        stay.all(|(_, corners)| {
            let after = corners.map(|at| {
                if at == moved {
                    place
                } else {
                    self.vertices[at]
                }
            });
            let normal = vec3::cross(vec3::sub(after[1], after[0]), vec3::sub(after[2], after[0]));
            let before = self.normal(corners);
            let after = vec3::normalize(normal, ULTRA_FINE_TOL);
            before
                .zip(after)
                .is_some_and(|(a, b)| vec3::dot(a, b) > 0.0)
        })
    }

    fn run(mut self) -> TriangleMesh {
        while let Some(Reverse(next)) = self.waiting.pop() {
            let [a, b] = next.edge;
            let is_current = next.ages == [self.ages[a], self.ages[b]];
            if is_current && self.is_permitted(next.edge, next.place) {
                self.collapse(next.edge, next.place);
            }
        }
        compact_mesh(&self.vertices, &self.triangles)
    }

    /// Give the triangles at `gone` to `kept`. The triangles between the two go away.
    fn move_triangles(&mut self, [kept, gone]: [usize; 2]) {
        for index in std::mem::take(&mut self.at_vertex[gone]) {
            let Some(corners) = self.triangles[index] else {
                continue;
            };
            let moved = corners.map(|at| if at == gone { kept } else { at });
            self.triangles[index] = (!corners.contains(&kept)).then_some(moved);
            self.at_vertex[kept].push(index);
        }
        self.at_vertex[kept].retain(|index| self.triangles[*index].is_some());
    }

    fn collapse(&mut self, [kept, gone]: [usize; 2], place: Vec3) {
        self.move_triangles([kept, gone]);
        self.vertices[kept] = place;
        self.quadrics[kept] = self.quadrics[kept].with(self.quadrics[gone]);
        self.is_border[kept] |= self.is_border[gone];
        self.ages[kept] += 1;
        self.ages[gone] += 1;
        for other in self.neighbours(kept) {
            self.offer([kept.min(other), kept.max(other)]);
        }
    }
}

/// The mesh with as few triangles as possible that is at most `limit` cm from `mesh`, and its
/// deviation in cm.
///
/// Example: `let (light, deviation) = reduced_within(&mesh, 0.005)?;`
pub(crate) fn reduced_within(
    mesh: &TriangleMesh,
    limit: f64,
) -> Result<(TriangleMesh, f64), MeshError> {
    mesh.validate()?;
    require_deviation(limit)?;
    let coarse = coarse_within(mesh, limit / 2.0);
    let coarse = coarse.as_ref().unwrap_or(mesh);
    let mut part = FIRST_TRY * limit;
    for _ in 0..MOST_TRIES {
        let reduced = Reduction::new(coarse, part).run();
        let deviation = mesh_deviation(mesh, &reduced);
        if deviation <= limit {
            return Ok((reduced, deviation));
        }
        part /= 2.0;
    }
    Ok((mesh.clone(), 0.0))
}

fn require_deviation(limit: f64) -> Result<(), MeshError> {
    match limit.is_finite() && limit > 0.0 {
        true => Ok(()),
        false => Err(MeshError::InvalidParameter(format!(
            "mesh reduce: deviation {limit} cm, expected more than 0"
        ))),
    }
}

/// A large mesh with fewer triangles at most `limit` cm from it, when there is one.
fn coarse_within(mesh: &TriangleMesh, limit: f64) -> Option<TriangleMesh> {
    if mesh.triangles.len() <= EXACT_TRIANGLES {
        return None;
    }
    let coarse = decimate_mesh_spatial_clustering(mesh, EXACT_TRIANGLES);
    (mesh_deviation(mesh, &coarse) <= limit).then_some(coarse)
}

#[cfg(test)]
#[path = "quadric_tests.rs"]
mod tests;
