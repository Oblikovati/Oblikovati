// SPDX-License-Identifier: GPL-2.0-only
//! The lines in which a plane cuts a triangle mesh (#4405).
//!
//! Each vertex is on one side of the plane, and a vertex in the plane belongs to the side of the
//! normal. Thus a triangle has no crossed side or two, and the lines join at the sides of the mesh.
//! No position is compared to find the next line.
use super::{TriangleMesh, canonical_edge, weld_duplicate_vertices};
use crate::{
    surfacing::NurbsCurve3D,
    tolerances::{GEOMETRIC_COINCIDENCE_TOL, SPATIAL_CLOSURE_TOL_CM},
    vec3,
};
use std::collections::BTreeMap;

type Vec3 = [f64; 3];
type Side = (usize, usize);

impl TriangleMesh {
    /// The curves of degree one in which the infinite plane `[origin, normal]` cuts the mesh. A
    /// closed section ends at its start. A plane that does not cut the mesh gives no curve.
    ///
    /// # Example
    /// `let curves = mesh.section_curves([[0.0; 3], [1.0, 0.0, 0.0]])?;`
    pub(crate) fn section_curves(&self, plane: [Vec3; 2]) -> Result<Vec<NurbsCurve3D>, String> {
        let welded = weld_duplicate_vertices(self, GEOMETRIC_COINCIDENCE_TOL);
        let welded = welded.map_err(|cause| cause.to_string())?;
        let paths = MeshCut::new(&welded, plane).paths();
        paths
            .into_iter()
            .map(|path| NurbsCurve3D::from_cvs(1, path, None))
            .collect()
    }
}

struct MeshCut<'a> {
    mesh: &'a TriangleMesh,
    /// The distance of each vertex from the plane.
    heights: Vec<f64>,
    /// The two crossed sides of each cut triangle.
    lines: Vec<[Side; 2]>,
    /// The lines that end at each crossed side.
    ends: BTreeMap<Side, Vec<usize>>,
}

impl<'a> MeshCut<'a> {
    fn new(mesh: &'a TriangleMesh, [origin, normal]: [Vec3; 2]) -> Self {
        let height = |at: &Vec3| vec3::dot(vec3::sub(*at, origin), normal);
        let heights: Vec<f64> = mesh.vertices.iter().map(height).collect();
        let crossed = |triangle: &[usize; 3]| crossed_sides(*triangle, &heights);
        let lines: Vec<[Side; 2]> = mesh.triangles.iter().filter_map(crossed).collect();
        let mut ends = BTreeMap::<Side, Vec<usize>>::new();
        for (index, line) in lines.iter().enumerate() {
            for side in line {
                ends.entry(*side).or_default().push(index);
            }
        }
        Self {
            mesh,
            heights,
            lines,
            ends,
        }
    }

    /// An open section starts at the border of the mesh, thus the closed ones come last.
    fn paths(&self) -> Vec<Vec<Vec3>> {
        let mut used = vec![false; self.lines.len()];
        let border = self.ends.iter().filter(|(_, lines)| lines.len() != 2);
        let mut paths = Vec::new();
        for (side, lines) in border.chain(&self.ends) {
            while lines.iter().any(|line| !used[*line]) {
                paths.push(self.places(&self.walk(*side, &mut used)));
            }
        }
        paths.retain(|path| path.len() > 1);
        paths
    }

    /// Go from line to line until the border, a side with more than two triangles, or the start.
    fn walk(&self, start: Side, used: &mut [bool]) -> Vec<Side> {
        let (mut at, mut sides) = (start, vec![start]);
        while let Some(line) = self.ends[&at].iter().copied().find(|line| !used[*line]) {
            used[line] = true;
            let [first, second] = self.lines[line];
            at = if first == at { second } else { first };
            sides.push(at);
            if self.ends[&at].len() != 2 {
                break;
            }
        }
        sides
    }

    /// A plane through a vertex crosses more than one side at the same place.
    fn places(&self, sides: &[Side]) -> Vec<Vec3> {
        let mut places: Vec<Vec3> = sides.iter().map(|side| self.place(*side)).collect();
        places.dedup_by(|next, last| vec3::dist(*next, *last) <= SPATIAL_CLOSURE_TOL_CM);
        places
    }

    fn place(&self, side: Side) -> Vec3 {
        crossing(self.mesh, side, &self.heights)
    }
}

/// The place with the height zero on a side with its ends on the two sides of a plane.
pub(super) fn crossing(mesh: &TriangleMesh, (from, to): Side, heights: &[f64]) -> Vec3 {
    let part = heights[from] / (heights[from] - heights[to]);
    let [start, end] = [from, to].map(|vertex| mesh.vertices[vertex]);
    vec3::add(start, vec3::scale(vec3::sub(end, start), part))
}

/// The two sides of a triangle that go from one side of a plane to the other one.
pub(super) fn crossed_sides([a, b, c]: [usize; 3], heights: &[f64]) -> Option<[Side; 2]> {
    let is_crossed = |(from, to): &Side| (heights[*from] < 0.0) != (heights[*to] < 0.0);
    let sides = [(a, b), (b, c), (c, a)].map(|(from, to)| canonical_edge(from, to));
    let mut crossed = sides.into_iter().filter(is_crossed);
    Some([crossed.next()?, crossed.next()?])
}

#[cfg(test)]
#[path = "section_tests.rs"]
mod tests;
