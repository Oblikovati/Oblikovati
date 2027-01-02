// SPDX-License-Identifier: GPL-2.0-only
//! SubD control cage representation and validation (Milestone M49 P4, #4257).

use super::{SubdError, canonical_edge};
use crate::surfacing::primary_surfaces::{vec_cross, vec_norm, vec_sub};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The sharpness of an edge or a vertex that stays sharp in the limit surface.
pub(super) const FULL_CREASE: f64 = 1.0;

/// Subdivision surface control cage supporting quads, n-gons, and edge/vertex creases.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubdCage {
    pub vertices: Vec<[f64; 3]>,
    pub faces: Vec<Vec<usize>>,
    /// Undirected edge crease sharpness keyed by `canonical_edge(v0, v1)`, in `0.0..=1.0`.
    #[serde(default)]
    pub edge_creases: BTreeMap<(usize, usize), f64>,
    /// Vertex crease sharpness keyed by vertex index, in `0.0..=1.0`.
    #[serde(default)]
    pub vertex_creases: BTreeMap<usize, f64>,
}

impl SubdCage {
    /// Construct and validate a SubD control cage from vertices and face loops.
    ///
    /// Example: `let cage = SubdCage::new(verts, faces)?;`
    pub fn new(vertices: Vec<[f64; 3]>, faces: Vec<Vec<usize>>) -> Result<Self, SubdError> {
        let cage = Self {
            vertices,
            faces,
            edge_creases: BTreeMap::new(),
            vertex_creases: BTreeMap::new(),
        };
        cage.validate()?;
        Ok(cage)
    }

    /// Create a centered axis-aligned box control cage for tests.
    #[cfg(test)]
    pub fn box_cage(w: f64, d: f64, h: f64) -> Result<Self, SubdError> {
        let (hx, hy, hz) = (0.5 * w, 0.5 * d, 0.5 * h);
        let vertices = vec![
            [-hx, -hy, -hz],
            [hx, -hy, -hz],
            [hx, hy, -hz],
            [-hx, hy, -hz],
            [-hx, -hy, hz],
            [hx, -hy, hz],
            [hx, hy, hz],
            [-hx, hy, hz],
        ];
        let faces = vec![
            vec![0, 3, 2, 1],
            vec![4, 5, 6, 7],
            vec![0, 1, 5, 4],
            vec![2, 3, 7, 6],
            vec![0, 4, 7, 3],
            vec![1, 2, 6, 5],
        ];
        Self::new(vertices, faces)
    }

    /// Create an open planar quad grid on `z = 0` for tests.
    #[cfg(test)]
    pub fn plane_grid(nx: usize, ny: usize, w: f64, d: f64) -> Result<Self, SubdError> {
        let cols = ny + 1;
        let mut vertices = Vec::with_capacity((nx + 1) * cols);
        for ix in 0..=nx {
            let x = -0.5 * w + w * (ix as f64 / nx as f64);
            for iy in 0..=ny {
                let y = -0.5 * d + d * (iy as f64 / ny as f64);
                vertices.push([x, y, 0.0]);
            }
        }
        let mut faces = Vec::with_capacity(nx * ny);
        for ix in 0..nx {
            for iy in 0..ny {
                let v00 = ix * cols + iy;
                let v10 = (ix + 1) * cols + iy;
                let v11 = (ix + 1) * cols + (iy + 1);
                let v01 = ix * cols + (iy + 1);
                faces.push(vec![v00, v10, v11, v01]);
            }
        }
        Self::new(vertices, faces)
    }

    /// Validate vertex coordinates, face topology/non-degeneracy, and crease bounds `[0.0, 1.0]`.
    ///
    /// Example: `cage.validate()?;`
    pub fn validate(&self) -> Result<(), SubdError> {
        if self.vertices.is_empty() {
            return Err(SubdError::InvalidCage("cage has no vertices".into()));
        }
        if self.faces.is_empty() {
            return Err(SubdError::InvalidCage("cage has no faces".into()));
        }
        validate_vertices(&self.vertices)?;
        for (fi, face) in self.faces.iter().enumerate() {
            validate_face(fi, face, &self.vertices)?;
        }
        validate_creases(
            self.vertices.len(),
            &self.edge_creases,
            &self.vertex_creases,
        )
    }

    /// Look up the sharpness of undirected edge `(a, b)`, returning `0.0` if smooth.
    pub fn edge_sharpness(&self, a: usize, b: usize) -> f64 {
        let key = canonical_edge(a, b);
        self.edge_creases.get(&key).copied().unwrap_or(0.0)
    }

    /// Look up the sharpness of vertex `v`, returning `0.0` if smooth.
    pub fn vertex_sharpness(&self, v: usize) -> f64 {
        self.vertex_creases.get(&v).copied().unwrap_or(0.0)
    }
}

fn validate_vertices(vertices: &[[f64; 3]]) -> Result<(), SubdError> {
    for (vi, p) in vertices.iter().enumerate() {
        if p.iter().any(|c| !c.is_finite()) {
            return Err(SubdError::InvalidCage(format!(
                "vertex {vi} has non-finite coordinates {p:?}"
            )));
        }
    }
    Ok(())
}

fn validate_creases(
    v_count: usize,
    edges: &BTreeMap<(usize, usize), f64>,
    verts: &BTreeMap<usize, f64>,
) -> Result<(), SubdError> {
    validate_edge_creases(v_count, edges)?;
    for (&v, &s) in verts {
        if v >= v_count {
            let msg = format!("vertex crease {v} out of range (vertex count {v_count})");
            return Err(SubdError::InvalidCage(msg));
        }
        validate_sharpness(s)?;
    }
    Ok(())
}

fn validate_edge_creases(
    v_count: usize,
    edges: &BTreeMap<(usize, usize), f64>,
) -> Result<(), SubdError> {
    for (&(v0, v1), &s) in edges {
        if v0 >= v_count || v1 >= v_count || v0 == v1 {
            return Err(SubdError::InvalidCage(format!(
                "edge crease ({v0}, {v1}) references invalid vertices (vertex count {v_count})"
            )));
        }
        validate_sharpness(s)?;
    }
    Ok(())
}

fn validate_sharpness(sharpness: f64) -> Result<(), SubdError> {
    if !sharpness.is_finite() || !(0.0..=1.0).contains(&sharpness) {
        return Err(SubdError::InvalidSharpness { sharpness });
    }
    Ok(())
}

fn validate_face(fi: usize, face: &[usize], vertices: &[[f64; 3]]) -> Result<(), SubdError> {
    if face.len() < 3 {
        return Err(SubdError::InvalidCage(format!(
            "face {fi} has {} vertices, expected >= 3",
            face.len()
        )));
    }
    validate_face_indices(fi, face, vertices.len())?;
    if vec_norm(polygon_area_vector(face, vertices)) < crate::tolerances::SINGULARITY_TOL {
        return Err(SubdError::InvalidCage(format!(
            "face {fi} is geometrically degenerate (zero area)"
        )));
    }
    Ok(())
}

fn validate_face_indices(fi: usize, face: &[usize], v_count: usize) -> Result<(), SubdError> {
    let mut seen = BTreeSet::new();
    for &vi in face {
        if vi >= v_count {
            let msg = format!("face {fi} vertex index {vi} out of range (vertex count {v_count})");
            return Err(SubdError::InvalidCage(msg));
        }
        if !seen.insert(vi) {
            return Err(SubdError::InvalidCage(format!(
                "face {fi} contains duplicate vertex index {vi}"
            )));
        }
    }
    Ok(())
}

pub(super) fn polygon_area_vector(face: &[usize], vertices: &[[f64; 3]]) -> [f64; 3] {
    let p0 = vertices[face[0]];
    let mut sum = [0.0; 3];
    for i in 1..(face.len() - 1) {
        let e1 = vec_sub(vertices[face[i]], p0);
        let e2 = vec_sub(vertices[face[i + 1]], p0);
        let c = vec_cross(e1, e2);
        sum[0] += c[0];
        sum[1] += c[1];
        sum[2] += c[2];
    }
    sum
}
