// SPDX-License-Identifier: GPL-2.0-only
//! The faces of one or more bodies that borders at the same place connect (#4405).

use super::{
    border_edges::edges_of,
    locator_geometry::{edge_place, nearest_place},
};
use crate::vec3::dist;
use martensite_tkbrep::topods::Shape;

type Vec3 = [f64; 3];

/// Two borders are one border up to this distance in cm: the G0 limit of the class-A tools.
const SAME_PLACE_CM: f64 = 0.001; // tol:class-a-g0 — 0.01 mm
/// Where two borders with the same ends must also be together.
const INSIDE: [f64; 3] = [0.25, 0.5, 0.75];

/// An edge with its two ends.
pub(super) struct EdgeSpan {
    edge: Shape,
    ends: [Vec3; 2],
}

impl EdgeSpan {
    pub(super) fn new(edge: Shape) -> Result<Self, String> {
        let ends = [edge_place(&edge, 0.0)?, edge_place(&edge, 1.0)?];
        Ok(Self { edge, ends })
    }

    /// The same edge, or an edge of a different body at the same place.
    pub(super) fn is_at(&self, other: &Self) -> Result<bool, String> {
        if self.edge.is_same(&other.edge) {
            return Ok(true);
        }
        let near = |a: usize, b: usize| dist(self.ends[a], other.ends[b]) <= SAME_PLACE_CM;
        let has_same_ends = (near(0, 0) && near(1, 1)) || (near(0, 1) && near(1, 0));
        Ok(has_same_ends && self.is_along(&other.edge)?)
    }

    fn is_along(&self, other: &Shape) -> Result<bool, String> {
        for part in INSIDE {
            let at = edge_place(&self.edge, part)?;
            if dist(nearest_place(other, at)?, at) > SAME_PLACE_CM {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

struct FaceEdges {
    face: Shape,
    edges: Vec<EdgeSpan>,
}

impl FaceEdges {
    fn new(face: Shape) -> Result<Self, String> {
        let edges = edges_of(&face)?.into_iter().map(EdgeSpan::new);
        let edges = edges.collect::<Result<_, _>>()?;
        Ok(Self { face, edges })
    }

    fn is_joined(&self, other: &Self) -> Result<bool, String> {
        for edge in &self.edges {
            for other in &other.edges {
                if edge.is_at(other)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

/// `start`, and each of the `faces` that shared borders connect with it.
pub(crate) fn joined_faces(start: &Shape, faces: Vec<Shape>) -> Result<Vec<Shape>, String> {
    let rest = faces.into_iter().filter(|it| !it.is_same(start));
    let mut rest = rest.map(FaceEdges::new).collect::<Result<Vec<_>, _>>()?;
    let mut found = vec![FaceEdges::new(start.clone())?];
    let mut next = 0;
    while next < found.len() {
        let mut left = Vec::new();
        for face in rest {
            match found[next].is_joined(&face)? {
                true => found.push(face),
                false => left.push(face),
            }
        }
        rest = left;
        next += 1;
    }
    Ok(found.into_iter().map(|it| it.face).collect())
}
