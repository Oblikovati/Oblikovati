// SPDX-License-Identifier: GPL-2.0-only
//! The mirror image of a cage, alone or joined to the cage (#4405).
use super::{SubdCage, SubdError, borders::border_edges, canonical_edge};
use crate::{surfacing::curve_tools::GEOM_EPS, vec3};
use std::collections::BTreeSet;

/// A mirror plane: a point on it and its unit normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MirrorPlane {
    origin: [f64; 3],
    normal: [f64; 3],
}

impl MirrorPlane {
    /// Example: `let plane = MirrorPlane::new([0.0; 3], [1.0, 0.0, 0.0])?;`
    pub(crate) fn new(origin: [f64; 3], normal: [f64; 3]) -> Result<Self, SubdError> {
        let reason = || SubdError::InvalidCage(format!("normal {normal:?}, expected a direction"));
        let normal = vec3::normalize(normal, GEOM_EPS).ok_or_else(reason)?;
        Ok(Self { origin, normal })
    }

    pub(super) fn height(self, at: [f64; 3]) -> f64 {
        vec3::dot(vec3::sub(at, self.origin), self.normal)
    }

    /// The point `steps` heights below `at`: 1 gives the plane, and 2 gives the other side.
    pub(super) fn lowered(self, at: [f64; 3], steps: f64) -> [f64; 3] {
        vec3::sub(at, vec3::scale(self.normal, steps * self.height(at)))
    }
}

impl SubdCage {
    /// The image of the cage on the other side of the plane. The faces turn round, thus they look
    /// out of the image.
    ///
    /// Example: `let image = cage.mirrored(plane)?;`
    pub(crate) fn mirrored(&self, plane: MirrorPlane) -> Result<SubdCage, SubdError> {
        let mut image = self.clone();
        for vertex in &mut image.vertices {
            *vertex = plane.lowered(*vertex, 2.0);
        }
        image.faces.iter_mut().for_each(|face| face.reverse());
        image.validate()?;
        Ok(image)
    }

    /// The cage and its image as one cage, or nothing when they do not meet at the plane.
    ///
    /// A vertex and its image join when they are at most `tolerance` apart. Only free borders
    /// join: a face that is on the plane goes away first and leaves such a border.
    ///
    /// Example: `let joined = cage.joined_with_image(plane, 0.001)?;`
    pub(crate) fn joined_with_image(
        &self,
        plane: MirrorPlane,
        tolerance: f64,
    ) -> Result<Option<SubdCage>, SubdError> {
        if !tolerance.is_finite() || tolerance < 0.0 {
            let reason = format!("weld tolerance {tolerance} cm, expected 0 or more");
            return Err(SubdError::InvalidCage(reason));
        }
        let gap = |vertex: &usize| 2.0 * plane.height(self.vertices[*vertex]).abs();
        let is_near = |vertex: &usize| gap(vertex) <= tolerance;
        let is_open = |face: &&Vec<usize>| !face.iter().all(is_near);
        let faces: Vec<_> = self.faces.iter().filter(is_open).cloned().collect();
        let border = border_edges(faces.iter()).into_iter();
        let seam = border.filter(|edge| edge.iter().all(is_near));
        let seam: BTreeSet<usize> = seam.flatten().collect();
        let joined = (!seam.is_empty()).then(|| self.welded(plane, faces, &seam));
        joined.transpose()
    }

    /// The faces and their images, with one vertex for a vertex on the seam and its image.
    fn welded(
        &self,
        plane: MirrorPlane,
        mut faces: Vec<Vec<usize>>,
        seam: &BTreeSet<usize>,
    ) -> Result<SubdCage, SubdError> {
        let copy = self.vertices.len();
        let step = |vertex: usize| if seam.contains(&vertex) { 0 } else { copy };
        let image = |vertex: usize| vertex + step(vertex);
        let turned = |face: &Vec<usize>| face.iter().rev().map(|at| image(*at)).collect();
        faces.extend(faces.iter().map(turned).collect::<Vec<_>>());
        let mut both = self.clone();
        for vertex in seam {
            both.vertices[*vertex] = plane.lowered(self.vertices[*vertex], 1.0);
        }
        let mirrored = self.vertices.iter().map(|at| plane.lowered(*at, 2.0));
        both.vertices.extend(mirrored);
        both.add_creases_of(self, image);
        both.with_faces(faces)
    }

    fn add_creases_of(&mut self, source: &SubdCage, image: impl Fn(usize) -> usize) {
        let edge = |(a, b): (usize, usize)| canonical_edge(image(a), image(b));
        let creases = source.edge_creases.iter();
        self.edge_creases
            .extend(creases.map(|(ends, sharp)| (edge(*ends), *sharp)));
        let creases = source.vertex_creases.iter();
        self.vertex_creases
            .extend(creases.map(|(at, sharp)| (image(*at), *sharp)));
    }
}

#[cfg(test)]
#[path = "mirror_tests.rs"]
mod tests;
