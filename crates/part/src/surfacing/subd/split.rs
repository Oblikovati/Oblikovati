// SPDX-License-Identifier: GPL-2.0-only
//! New vertices on the edges of a cage and new edges across its faces (#4405).
use super::{SubdCage, SubdError, borders::face_edges, canonical_edge};
use crate::vec3;

/// Where a new vertex is in a face with four corners. The first number goes from corner 0 to
/// corner 1, and the second one from corner 0 to corner 3.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct FacePlace {
    pub(super) face: usize,
    pub(super) at: [f64; 2],
}

/// The new vertices of a cage, each with its place in the cage before the change.
pub(super) type NewVertices = Vec<(usize, FacePlace)>;

impl SubdCage {
    /// Put a vertex on an edge. All faces of the edge get it, and a crease goes to both parts.
    ///
    /// Example: `let middle = cage.split_edge([0, 1], 0.5);`
    pub(super) fn split_edge(&mut self, [from, to]: [usize; 2], share: f64) -> usize {
        let made = self.vertices.len();
        let ends = [from, to].map(|end| self.vertices[end]);
        self.vertices.push(vec3::lerp(ends[0], ends[1], share));
        for face in &mut self.faces {
            let edge = canonical_edge(from, to);
            let has_edge = |[a, b]: [usize; 2]| canonical_edge(a, b) == edge;
            let place = face_edges(face).position(has_edge);
            if let Some(at) = place {
                face.insert(at + 1, made);
            }
        }
        if let Some(sharp) = self.edge_creases.remove(&canonical_edge(from, to)) {
            for end in [from, to] {
                self.edge_creases.insert(canonical_edge(end, made), sharp);
            }
        }
        made
    }

    /// Divide a face along a new edge between two of its vertices. The second part gets the last
    /// number, thus the numbers of all other faces stay.
    pub(super) fn divide_face(&mut self, face: usize, ends: [usize; 2]) -> Result<(), SubdError> {
        let corners = &self.faces[face];
        let place = |vertex: usize| corners.iter().position(|corner| *corner == vertex);
        let (Some(first), Some(last)) = (place(ends[0]), place(ends[1])) else {
            return Err(SubdError::InvalidCage(format!(
                "vertices {ends:?}: expected two vertices of face {face}"
            )));
        };
        let (first, last) = (first.min(last), first.max(last));
        let part = corners[first..=last].to_vec();
        let rest = corners[last..].iter().chain(&corners[..=first]);
        self.faces[face] = rest.copied().collect();
        self.faces.push(part);
        Ok(())
    }

    /// The face that uses an edge in this direction.
    pub(super) fn face_along(&self, edge: [usize; 2]) -> Option<usize> {
        let mut faces = self.faces.iter();
        faces.position(|face| face_edges(face).any(|own| own == edge))
    }
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
