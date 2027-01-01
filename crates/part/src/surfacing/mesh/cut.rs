// SPDX-License-Identifier: GPL-2.0-only
//! A mesh that is cut along a curve of degree 1 on it (#4405).
//!
//! The curve becomes a chain of sides of the mesh, and then the sides divide the triangles into two
//! regions. Only sides of the mesh are split, thus each region keeps the shape of the mesh.
use super::{
    MeshError, TriangleMesh, canonical_edge,
    nearest::distance_to_triangle,
    repair_helpers::compact_mesh,
    shells::{Groups, sides},
};
use crate::{
    tolerances::{GEOMETRIC_COINCIDENCE_TOL, SPATIAL_CLOSURE_TOL_CM},
    vec3,
};
use std::collections::BTreeSet;

type Vec3 = [f64; 3];

/// The two regions of `mesh` beside the points of a curve of degree 1: first the region on the left
/// side of its direction, and then the rest of the mesh. A curve that does not divide the mesh, or
/// that is not on it, is refused.
///
/// Example: `let [inside, outside] = cut_mesh(&mesh, &square)?;`
pub(crate) fn cut_mesh(
    mesh: &TriangleMesh,
    curve: &[Vec3],
) -> Result<[TriangleMesh; 2], MeshError> {
    mesh.validate()?;
    let mut scored = ScoredMesh::new(mesh);
    let stops = curve.iter().map(|at| scored.add_point(*at));
    let mut stops = stops.collect::<Result<Vec<_>, _>>()?;
    stops.dedup();
    let mut chain = Vec::new();
    for ends in stops.windows(2) {
        scored.add_line([ends[0], ends[1]], &mut chain)?;
    }
    scored.regions(&chain)
}

fn refused(expected: impl std::fmt::Display) -> MeshError {
    MeshError::InvalidParameter(format!("mesh cut: expected {expected}"))
}

struct ScoredMesh {
    vertices: Vec<Vec3>,
    triangles: Vec<[usize; 3]>,
    /// The triangles at each vertex.
    around: Vec<Vec<usize>>,
}

/// The plane through a line of the curve, which goes across the mesh.
struct LinePlane {
    start: Vec3,
    along: Vec3,
    normal: Vec3,
}

impl LinePlane {
    fn height(&self, at: Vec3) -> f64 {
        vec3::dot(vec3::sub(at, self.start), self.normal)
    }

    fn progress(&self, from: Vec3, to: Vec3) -> f64 {
        vec3::dot(vec3::sub(to, from), self.along)
    }
}

/// Where a line leaves a triangle.
enum Exit {
    Vertex(usize),
    Side([usize; 2], Vec3),
}

impl ScoredMesh {
    fn new(mesh: &TriangleMesh) -> Self {
        let mut around = vec![Vec::new(); mesh.vertices.len()];
        for (index, corners) in mesh.triangles.iter().enumerate() {
            corners
                .iter()
                .for_each(|corner| around[*corner].push(index));
        }
        Self {
            vertices: mesh.vertices.clone(),
            triangles: mesh.triangles.clone(),
            around,
        }
    }

    /// The vertex at a point of the curve. It is a new one when the mesh has none there.
    fn add_point(&mut self, at: Vec3) -> Result<usize, MeshError> {
        let gap = |corners: &[usize; 3]| {
            distance_to_triangle(corners.map(|corner| self.vertices[corner]), at)
        };
        let gaps = self.triangles.iter().map(gap).enumerate();
        let nearest = gaps.min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
        let (triangle, _) = nearest
            .filter(|(_, gap)| *gap <= SPATIAL_CLOSURE_TOL_CM)
            .ok_or_else(|| refused(format!("a curve on the mesh, got the point {at:?} cm")))?;
        let corners = self.triangles[triangle];
        let is_at =
            |corner: &&usize| vec3::dist(self.vertices[**corner], at) <= GEOMETRIC_COINCIDENCE_TOL;
        if let Some(corner) = corners.iter().find(is_at) {
            return Ok(*corner);
        }
        Ok(match self.side_at(corners, at) {
            Some(side) => self.split_side(side, at),
            None => self.split_triangle(triangle, at),
        })
    }

    fn side_at(&self, [a, b, c]: [usize; 3], at: Vec3) -> Option<[usize; 2]> {
        let is_on = |[from, to]: &[usize; 2]| {
            let [start, end] = [*from, *to].map(|vertex| self.vertices[vertex]);
            // A triangle without an area is its side.
            distance_to_triangle([start, end, end], at) <= GEOMETRIC_COINCIDENCE_TOL
        };
        [[a, b], [b, c], [c, a]].into_iter().find(is_on)
    }

    fn add_vertex(&mut self, at: Vec3) -> usize {
        self.vertices.push(at);
        self.around.push(Vec::new());
        self.vertices.len() - 1
    }

    fn add_triangle(&mut self, corners: [usize; 3]) {
        let index = self.triangles.len();
        self.triangles.push(corners);
        corners
            .iter()
            .for_each(|corner| self.around[*corner].push(index));
    }

    /// Put `new` in the place of the corner `old` of a triangle.
    fn replace_corner(&mut self, triangle: usize, old: usize, new: usize) {
        let corners = &mut self.triangles[triangle];
        for corner in corners.iter_mut().filter(|corner| **corner == old) {
            *corner = new;
        }
        self.around[old].retain(|other| *other != triangle);
        self.around[new].push(triangle);
    }

    fn split_triangle(&mut self, triangle: usize, at: Vec3) -> usize {
        let [a, b, c] = self.triangles[triangle];
        let middle = self.add_vertex(at);
        self.replace_corner(triangle, c, middle);
        self.add_triangle([b, c, middle]);
        self.add_triangle([c, a, middle]);
        middle
    }

    /// Each triangle at the side becomes two triangles.
    fn split_side(&mut self, [from, to]: [usize; 2], at: Vec3) -> usize {
        let middle = self.add_vertex(at);
        for triangle in self.common_triangles(from, to) {
            let second =
                self.triangles[triangle].map(|corner| if corner == from { middle } else { corner });
            self.replace_corner(triangle, to, middle);
            self.add_triangle(second);
        }
        middle
    }

    fn common_triangles(&self, one: usize, other: usize) -> Vec<usize> {
        let has_other = |triangle: &usize| self.triangles[*triangle].contains(&other);
        self.around[one].iter().copied().filter(has_other).collect()
    }

    /// Add the sides of the mesh between two points of the curve to `chain`.
    fn add_line(
        &mut self,
        [start, end]: [usize; 2],
        chain: &mut Vec<[usize; 2]>,
    ) -> Result<(), MeshError> {
        let plane = self.line_plane(start, end)?;
        let mut at = start;
        while self.common_triangles(at, end).is_empty() {
            let next = match self.exit(&plane, at) {
                Some(Exit::Vertex(vertex)) => vertex,
                Some(Exit::Side(side, place)) => self.split_side(side, place),
                None => return Err(self.off_mesh(start, end)),
            };
            chain.push([at, next]);
            at = next;
        }
        chain.push([at, end]);
        Ok(())
    }

    fn off_mesh(&self, start: usize, end: usize) -> MeshError {
        let [start, end] = [start, end].map(|vertex| self.vertices[vertex]);
        refused(format!(
            "a curve that stays on the mesh, got a line from {start:?} to {end:?} cm"
        ))
    }

    fn line_plane(&self, start: usize, end: usize) -> Result<LinePlane, MeshError> {
        let [from, to] = [start, end].map(|vertex| self.vertices[vertex]);
        let along = vec3::sub(to, from);
        let triangles = self.around[start].iter().chain(&self.around[end]);
        let up = triangles.fold([0.0; 3], |sum, triangle| {
            vec3::add(sum, self.double_area(*triangle))
        });
        let normal = vec3::cross(along, up);
        let size = vec3::dot(normal, normal).sqrt();
        if size <= 0.0 {
            return Err(self.off_mesh(start, end));
        }
        Ok(LinePlane {
            start: from,
            along,
            normal: vec3::scale(normal, 1.0 / size),
        })
    }

    fn double_area(&self, triangle: usize) -> Vec3 {
        let [a, b, c] = self.triangles[triangle].map(|corner| self.vertices[corner]);
        vec3::cross(vec3::sub(b, a), vec3::sub(c, a))
    }

    /// The next place of the line after the vertex `at`: the one that goes most directly to its end.
    fn exit(&self, plane: &LinePlane, at: usize) -> Option<Exit> {
        let from = self.vertices[at];
        let found = self.around[at].iter().filter_map(|triangle| {
            let (exit, place) = self.exit_of(plane, *triangle, at)?;
            let ahead = plane.progress(from, place) / vec3::dist(from, place);
            (ahead > 0.0).then_some((ahead, exit))
        });
        found
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, exit)| exit)
    }

    fn exit_of(&self, plane: &LinePlane, triangle: usize, at: usize) -> Option<(Exit, Vec3)> {
        let corners = self.triangles[triangle];
        let own = corners.iter().position(|corner| *corner == at)?;
        let side = [corners[(own + 1) % 3], corners[(own + 2) % 3]];
        let places = side.map(|vertex| self.vertices[vertex]);
        let heights = places.map(|place| plane.height(place));
        let is_in_plane = |height: &f64| height.abs() <= GEOMETRIC_COINCIDENCE_TOL;
        if let Some(index) = heights.iter().position(is_in_plane) {
            return Some((Exit::Vertex(side[index]), places[index]));
        }
        if (heights[0] < 0.0) == (heights[1] < 0.0) {
            return None;
        }
        let share = heights[0] / (heights[0] - heights[1]);
        let place = vec3::add(
            places[0],
            vec3::scale(vec3::sub(places[1], places[0]), share),
        );
        Some((Exit::Side(side, place), place))
    }

    /// The region on the left side of the chain, and the rest.
    fn regions(&self, chain: &[[usize; 2]]) -> Result<[TriangleMesh; 2], MeshError> {
        let mut groups = self.groups_without(chain);
        let left = self.groups_beside(chain.iter().copied(), &mut groups);
        let right = self.groups_beside(chain.iter().map(|[a, b]| [*b, *a]), &mut groups);
        if left.is_empty() || right.is_empty() || !left.is_disjoint(&right) {
            return Err(refused(
                "a curve that divides the mesh: a closed one, or from border to border",
            ));
        }
        let is_left: Vec<bool> = (0..self.triangles.len())
            .map(|triangle| left.contains(&groups.first(triangle)))
            .collect();
        Ok([true, false].map(|side| self.part(&is_left, side)))
    }

    /// The triangles that are connected without a step over a side of the chain.
    fn groups_without(&self, chain: &[[usize; 2]]) -> Groups {
        let cuts: BTreeSet<_> = chain.iter().map(|[a, b]| canonical_edge(*a, *b)).collect();
        let mut groups = Groups::new(self.triangles.len());
        let open = sides(&self.triangles).into_iter();
        for (_, at_side) in open.filter(|(side, _)| !cuts.contains(side)) {
            for pair in at_side.windows(2) {
                groups.join(pair[0], pair[1]);
            }
        }
        groups
    }

    /// The groups of the triangles that go along the lines in their direction.
    fn groups_beside(
        &self,
        lines: impl Iterator<Item = [usize; 2]>,
        groups: &mut Groups,
    ) -> BTreeSet<usize> {
        let mut found = BTreeSet::new();
        for [from, to] in lines {
            for triangle in self.common_triangles(from, to) {
                let [a, b, c] = self.triangles[triangle];
                if [[a, b], [b, c], [c, a]].contains(&[from, to]) {
                    found.insert(groups.first(triangle));
                }
            }
        }
        found
    }

    fn part(&self, is_left: &[bool], side: bool) -> TriangleMesh {
        let kept = self.triangles.iter().zip(is_left);
        let kept: Vec<_> = kept
            .map(|(corners, left)| (*left == side).then_some(*corners))
            .collect();
        compact_mesh(&self.vertices, &kept)
    }
}

#[cfg(test)]
#[path = "cut_tests.rs"]
mod tests;
