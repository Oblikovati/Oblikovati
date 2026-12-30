// SPDX-License-Identifier: GPL-2.0-only
//! A cage with a second layer of vertices, which gives the body a thickness (#4405).
use super::{SubdCage, SubdError, cage::FULL_CREASE, canonical_edge};
use crate::{surfacing::curve_tools::GEOM_EPS, vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

type Vector = [f64; 3];

/// How the border of a sheet closes between its two layers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThickenBorder {
    /// Side faces with creases.
    Sharp,
    /// Side faces that are smooth with both layers.
    Soft,
    /// No side faces: the layers are two sheets.
    NoEdge,
}

/// An axis nearer than this to the plane of a flat sheet gives no thickness. The kernel uses the
/// same limit for a plane.
const LEAST_RISE: f64 = 1.0e-3;

impl SubdCage {
    /// The cage and a copy of it at `thickness` along the normals or along `axis`. A negative
    /// thickness puts the copy on the other side. The type tells how the border closes.
    ///
    /// Example: `let plate = sheet.thickened(0.3, None, ThickenBorder::Sharp)?;`
    pub(crate) fn thickened(
        &self,
        thickness: f64,
        axis: Option<Vector>,
        border: ThickenBorder,
    ) -> Result<SubdCage, SubdError> {
        let normals = self.vertex_normals()?;
        let steps = steps(thickness, axis, &normals)?;
        let rises = steps.iter().zip(&normals).map(|(a, b)| vec3::dot(*a, *b));
        let is_above = rises.sum::<f64>() * thickness > 0.0;
        let moved = self.vertices.iter().zip(&steps);
        let moved = moved.map(|(at, step)| vec3::add(*at, vec3::scale(*step, thickness)));
        let mut vertices = self.vertices.clone();
        vertices.extend(moved);
        let layers = Layers::new(self, is_above);
        let mut cage = SubdCage::new(vertices, layers.faces(border))?;
        layers.add_creases(&mut cage, border);
        Ok(cage)
    }

    /// The mean direction of the faces around each vertex.
    fn vertex_normals(&self) -> Result<Vec<Vector>, SubdError> {
        let mut sums = vec![[0.0; 3]; self.vertices.len()];
        for face in &self.faces {
            for (at, vertex) in face.iter().enumerate() {
                let beside = |step: usize| self.vertices[face[(at + step) % face.len()]];
                let own = self.vertices[*vertex];
                let [next, before] = [beside(1), beside(face.len() - 1)];
                let turn = vec3::cross(vec3::sub(next, own), vec3::sub(before, own));
                if let Some(turn) = vec3::normalize(turn, GEOM_EPS) {
                    sums[*vertex] = vec3::add(sums[*vertex], turn);
                }
            }
        }
        let normals = sums.iter().enumerate().map(|(vertex, sum)| {
            let reason = || format!("the faces around vertex {vertex} have no common side");
            vec3::normalize(*sum, GEOM_EPS).ok_or_else(|| SubdError::InvalidCage(reason()))
        });
        normals.collect()
    }
}

/// The step of each vertex for a thickness of 1.
fn steps(
    thickness: f64,
    axis: Option<Vector>,
    normals: &[Vector],
) -> Result<Vec<Vector>, SubdError> {
    if !thickness.is_finite() || thickness.abs() <= GEOM_EPS {
        let reason = format!("thickness {thickness} cm, expected a length other than 0");
        return Err(SubdError::InvalidCage(reason));
    }
    match axis {
        None => Ok(normals.to_vec()),
        Some(axis) => Ok(vec![step_along(axis, normals)?; normals.len()]),
    }
}

/// The step of all vertices for a thickness of 1. A flat sheet that contains the axis also goes
/// along its normal, because the axis alone gives no thickness.
fn step_along(axis: Vector, normals: &[Vector]) -> Result<Vector, SubdError> {
    let reason = || SubdError::InvalidCage(format!("axis {axis:?}, expected a direction"));
    let axis = vec3::normalize(axis, GEOM_EPS).ok_or_else(reason)?;
    let rise = |normal: &&Vector| vec3::dot(axis, **normal).abs();
    let steepest = normals.iter().max_by(|a, b| rise(a).total_cmp(&rise(b)));
    Ok(match steepest {
        Some(normal) if rise(&normal) <= LEAST_RISE => vec3::add(axis, *normal),
        _ => axis,
    })
}

/// The two layers of the new cage. The numbers of the copy start after those of the source.
struct Layers<'a> {
    source: &'a SubdCage,
    /// The first numbers of the layer whose faces keep their side, and of the other layer.
    top: usize,
    bottom: usize,
    /// The edges with one face, in the direction of that face.
    border: Vec<[usize; 2]>,
}

impl<'a> Layers<'a> {
    fn new(source: &'a SubdCage, is_above: bool) -> Self {
        let copy = source.vertices.len();
        let (top, bottom) = if is_above { (copy, 0) } else { (0, copy) };
        let mut uses = BTreeMap::<_, (usize, [usize; 2])>::new();
        for face in &source.faces {
            for (at, start) in face.iter().enumerate() {
                let edge = [*start, face[(at + 1) % face.len()]];
                let entry = uses.entry(canonical_edge(edge[0], edge[1]));
                entry.or_insert((0, edge)).0 += 1;
            }
        }
        let border = uses.into_values().filter(|(count, _)| *count == 1);
        Self {
            source,
            top,
            bottom,
            border: border.map(|(_, edge)| edge).collect(),
        }
    }

    fn faces(&self, border: ThickenBorder) -> Vec<Vec<usize>> {
        let faces = self.source.faces.iter();
        let above = faces.clone().map(|face| shifted(face.iter(), self.top));
        let below = faces.map(|face| shifted(face.iter().rev(), self.bottom));
        let sides = self.border.iter().map(|[a, b]| {
            let (top, bottom) = (self.top, self.bottom);
            vec![b + top, a + top, a + bottom, b + bottom]
        });
        let has_sides = border != ThickenBorder::NoEdge;
        let sides = sides.filter(|_| has_sides);
        above.chain(below).chain(sides).collect()
    }

    /// Both layers have the creases of the source. A sharp border has creases too.
    fn add_creases(&self, cage: &mut SubdCage, border: ThickenBorder) {
        for layer in [self.top, self.bottom] {
            let edges = self.source.edge_creases.iter();
            let edges = edges.map(|((a, b), sharpness)| ((a + layer, b + layer), *sharpness));
            cage.edge_creases.extend(edges);
            let vertices = self.source.vertex_creases.iter();
            let vertices = vertices.map(|(vertex, sharpness)| (vertex + layer, *sharpness));
            cage.vertex_creases.extend(vertices);
        }
        if border == ThickenBorder::Sharp {
            let edges = self.sharp_edges().into_iter();
            cage.edge_creases
                .extend(edges.map(|edge| (edge, FULL_CREASE)));
        }
    }

    /// The border of both layers, and the edges between the layers at the corners of the border. A
    /// corner of a sheet has one face.
    fn sharp_edges(&self) -> Vec<(usize, usize)> {
        let (top, bottom) = (self.top, self.bottom);
        let layers = self
            .border
            .iter()
            .flat_map(|[a, b]| [top, bottom].map(|layer| canonical_edge(a + layer, b + layer)));
        let mut faces_at = BTreeMap::<usize, usize>::new();
        for vertex in self.source.faces.iter().flatten() {
            *faces_at.entry(*vertex).or_default() += 1;
        }
        let corners = faces_at.iter().filter(|(_, count)| **count == 1);
        let upright = corners.map(|(vertex, _)| canonical_edge(vertex + top, vertex + bottom));
        layers.chain(upright).collect()
    }
}

fn shifted<'a>(face: impl Iterator<Item = &'a usize>, by: usize) -> Vec<usize> {
    face.map(|vertex| vertex + by).collect()
}

#[cfg(test)]
#[path = "thicken_tests.rs"]
mod tests;
