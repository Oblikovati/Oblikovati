// SPDX-License-Identifier: GPL-2.0-only
//! Triangles that close a hole in a mesh. The patch of a hole in a smooth region continues the
//! shape of the region, and the patch of an open side of a box is flat (#4405).

use super::{
    canonical_edge,
    hole_refine::FlatPatch,
    io::triangle_normal,
    repair_helpers::{LoopFrame, build_vertex_neighbors, triangulate_loop},
    thin_plate::ThinPlate,
};
use crate::surfacing::primary_surfaces::{vec_dist, vec_dot};
use std::collections::{BTreeMap, BTreeSet};

/// A patch continues the mesh when the angle between them is less than 45 degrees.
const SAME_WAY: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Rows of points around the hole that give the patch its height and its slope.
const ROWS_AROUND: usize = 2;
/// The time to find the shape increases with the third power of this number. More points around
/// one hole do not make the patch better.
const MAX_SUPPORTS: usize = 600;

/// The shape of the triangles in a hole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PatchShape {
    /// New points continue the curved region around the hole.
    Faired,
    /// Triangles between the points of the border only.
    Flat,
}

/// The points that a patch adds to the mesh, and its triangles.
#[derive(Debug)]
pub(super) struct HolePatch {
    pub(super) points: Vec<[f64; 3]>,
    pub(super) triangles: Vec<[usize; 3]>,
}

/// The mesh around its holes.
pub(super) struct Surroundings<'a> {
    vertices: &'a [[f64; 3]],
    neighbors: Vec<Vec<usize>>,
    /// The normal of the triangle beside each edge of the border.
    normals: BTreeMap<(usize, usize), [f64; 3]>,
}

impl<'a> Surroundings<'a> {
    pub(super) fn new(vertices: &'a [[f64; 3]], triangles: &[[usize; 3]]) -> Self {
        let mut normals = BTreeMap::new();
        for &[a, b, c] in triangles {
            let Some(normal) = triangle_normal(vertices, a, b, c) else {
                continue;
            };
            for (u, v) in [(a, b), (b, c), (c, a)] {
                normals.insert(canonical_edge(u, v), normal);
            }
        }
        Self {
            vertices,
            neighbors: build_vertex_neighbors(vertices.len(), triangles),
            normals,
        }
    }

    /// The patch that closes the loop `border`. The new points come after `first_new` others, and a
    /// faired patch has points for edges of about `longest` cm.
    ///
    /// Example: `let patch = surroundings.patch(&border, 12, (PatchShape::Faired, 1.0))?;`
    pub(super) fn patch(
        &self,
        border: &[usize],
        first_new: usize,
        (shape, longest): (PatchShape, f64),
    ) -> Result<HolePatch, String> {
        let frame = LoopFrame::new(self.vertices, border)?;
        let way = self.way_of_mesh(border, &frame);
        if way < -SAME_WAY {
            return Err(outer_border(border.len()));
        }
        let mut flat = self.flat_patch(border, &frame)?;
        let mut points = Vec::new();
        if way > SAME_WAY && shape == PatchShape::Faired {
            flat.refine_to(longest);
            points = self.heights(border, &frame, &flat.points[border.len()..])?;
        }
        let triangles = in_mesh(&flat.triangles, border, first_new);
        Ok(HolePatch { points, triangles })
    }

    fn flat_patch(&self, border: &[usize], frame: &LoopFrame) -> Result<FlatPatch, String> {
        let points = border.iter().map(|&at| frame.flat(self.vertices[at]));
        let triangles = triangulate_loop(self.vertices, border, frame)?;
        Ok(FlatPatch::new(points.collect(), triangles))
    }

    fn border_edges(border: &[usize]) -> impl Iterator<Item = (usize, usize)> + '_ {
        let next = border.iter().cycle().skip(1);
        border.iter().copied().zip(next.copied())
    }

    fn border_length(&self, border: &[usize]) -> f64 {
        let edges = Self::border_edges(border);
        edges
            .map(|(u, v)| vec_dist(self.vertices[u], self.vertices[v]))
            .sum()
    }

    /// The mean cosine of the angle between the patch and the triangles at its border: 1 when they
    /// continue each other, and -1 when the patch is on the mesh.
    fn way_of_mesh(&self, border: &[usize], frame: &LoopFrame) -> f64 {
        let part = |(u, v): (usize, usize)| {
            let normal = self.normals.get(&canonical_edge(u, v))?;
            let length = vec_dist(self.vertices[u], self.vertices[v]);
            Some(length * vec_dot(*normal, frame.normal))
        };
        let sum: f64 = Self::border_edges(border).filter_map(part).sum();
        sum / self.border_length(border)
    }

    /// The new points on the smooth surface through the border and the rows around it.
    fn heights(
        &self,
        border: &[usize],
        frame: &LoopFrame,
        flat: &[[f64; 2]],
    ) -> Result<Vec<[f64; 3]>, String> {
        if flat.is_empty() {
            return Ok(Vec::new());
        }
        let around = self.rows_around(border);
        let every = around.len().div_ceil(MAX_SUPPORTS);
        let supports = around.iter().step_by(every).map(|&at| {
            let place = self.vertices[at];
            (frame.flat(place), frame.height(place))
        });
        let plate = ThinPlate::through(&supports.collect::<Vec<_>>())?;
        let lifted = flat.iter().map(|&at| frame.lift(at, plate.height(at)));
        Ok(lifted.collect())
    }

    /// The points of the border, and the points in the rows around the hole.
    fn rows_around(&self, border: &[usize]) -> Vec<usize> {
        let mut found: BTreeSet<usize> = border.iter().copied().collect();
        let mut row = found.clone();
        for _ in 0..ROWS_AROUND {
            let next = row.iter().flat_map(|&at| &self.neighbors[at]).copied();
            row = next.filter(|at| !found.contains(at)).collect();
            found.extend(&row);
        }
        found.into_iter().collect()
    }
}

fn outer_border(count: usize) -> String {
    format!(
        "outer border with {count} edges: expected a hole, because a patch here lies on the mesh"
    )
}

/// The triangles with the numbers of the mesh: a point after the border is a new one.
fn in_mesh(triangles: &[[usize; 3]], border: &[usize], first_new: usize) -> Vec<[usize; 3]> {
    let place = |at: usize| {
        let added = at.checked_sub(border.len());
        added.map_or_else(|| border[at], |new| first_new + new)
    };
    triangles.iter().map(|corners| corners.map(place)).collect()
}

#[cfg(test)]
#[path = "hole_patch_tests.rs"]
mod tests;
