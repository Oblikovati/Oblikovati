// SPDX-License-Identifier: GPL-2.0-only
//! A half cage whose surface continues without a bend into its mirror image (#4405).
use super::{MirrorPlane, SubdCage, SubdError, canonical_edge, chains::refused};
use crate::{tolerances::GEOMETRIC_COINCIDENCE_TOL, vec3};
use std::collections::{BTreeMap, BTreeSet};

impl SubdCage {
    /// Put the vertices that are at most `tolerance` cm from the plane on it, and make the edges
    /// that leave the plane square to it. A sharp seam keeps the vertices beside it, because its
    /// two halves do not meet without a bend.
    ///
    /// Example: `let half = cage.aligned_to_plane(plane, 0.1)?;`
    pub(crate) fn aligned_to_plane(
        &self,
        plane: MirrorPlane,
        tolerance: f64,
    ) -> Result<SubdCage, SubdError> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            let reason = format!("welding tolerance {tolerance} cm, expected more than 0");
            return Err(refused(reason));
        }
        let seam = self.seam_near(plane, tolerance)?;
        let mut made = self.clone();
        for vertex in &seam {
            made.vertices[*vertex] = plane.lowered(self.vertices[*vertex], 1.0);
        }
        for (vertex, sides) in self.beside_seam(&seam) {
            made.put_square(plane, vertex, &sides);
        }
        made.validate()?;
        Ok(made)
    }

    /// Move a vertex to the line that is square to the plane at the center of its seam vertices.
    fn put_square(&mut self, plane: MirrorPlane, vertex: usize, seam: &[usize]) {
        let at = self.vertices[vertex];
        let sum = seam.iter().map(|side| self.vertices[*side]);
        let foot = vec3::scale(sum.fold([0.0; 3], vec3::add), 1.0 / seam.len() as f64);
        self.vertices[vertex] = vec3::add(foot, vec3::sub(at, plane.lowered(at, 1.0)));
    }

    /// The ends of the border edges at the plane. A plane through the middle of a body also goes
    /// through vertices, but the body has no open side there, and no image can continue it.
    fn seam_near(&self, plane: MirrorPlane, tolerance: f64) -> Result<BTreeSet<usize>, SubdError> {
        let far = |edge: &[usize; 2]| {
            let ends = edge.map(|end| plane.height(self.vertices[end]).abs());
            ends[0].max(ends[1])
        };
        let border = self.border();
        let nearest = border.iter().map(far).fold(f64::INFINITY, f64::min);
        // The places are from a calculation, thus the limit has the size of its rounding.
        let limit = tolerance + GEOMETRIC_COINCIDENCE_TOL;
        if nearest > limit {
            return Err(refused(format!(
                "the nearest edge of an open border is {nearest} cm from the symmetry plane, \
                 expected at most {tolerance} cm"
            )));
        }
        let seam = border.into_iter().filter(|edge| far(edge) <= limit);
        Ok(seam.flatten().collect())
    }

    /// The vertices with an edge to a smooth part of the seam, each with its ends of these edges.
    fn beside_seam(&self, seam: &BTreeSet<usize>) -> BTreeMap<usize, Vec<usize>> {
        let is_sharp = |vertex: usize, other: &usize| {
            let edge = canonical_edge(vertex, *other);
            seam.contains(other) && self.edge_creases.get(&edge).is_some_and(|it| *it > 0.0)
        };
        let mut found = BTreeMap::<usize, Vec<usize>>::new();
        for (vertex, others) in self.vertices_beside().into_iter().enumerate() {
            if !seam.contains(&vertex) || others.iter().any(|other| is_sharp(vertex, other)) {
                continue;
            }
            for other in others.difference(seam) {
                found.entry(*other).or_default().push(vertex);
            }
        }
        found
    }
}

#[cfg(test)]
#[path = "symmetry_seam_tests.rs"]
mod tests;
