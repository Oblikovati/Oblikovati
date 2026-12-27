// SPDX-License-Identifier: GPL-2.0-only
//! SubD control cage representation and validation (Milestone M49 P4, #4257).

use super::{SubdError, canonical_edge};
use crate::surfacing::primary_surfaces::{vec_cross, vec_norm, vec_sub};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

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
        for (vi, p) in self.vertices.iter().enumerate() {
            if p.iter().any(|c| !c.is_finite()) {
                return Err(SubdError::InvalidCage(format!(
                    "vertex {vi} has non-finite coordinates {p:?}"
                )));
            }
        }
        let v_count = self.vertices.len();
        for (fi, face) in self.faces.iter().enumerate() {
            validate_face(fi, face, &self.vertices)?;
        }
        for (&(v0, v1), &sharpness) in &self.edge_creases {
            if v0 >= v_count || v1 >= v_count || v0 == v1 {
                return Err(SubdError::InvalidCage(format!(
                    "edge crease ({v0}, {v1}) references invalid vertices (vertex count {v_count})"
                )));
            }
            if !sharpness.is_finite() || !(0.0..=1.0).contains(&sharpness) {
                return Err(SubdError::InvalidSharpness { sharpness });
            }
        }
        for (&v, &sharpness) in &self.vertex_creases {
            if v >= v_count {
                return Err(SubdError::InvalidCage(format!(
                    "vertex crease {v} out of range (vertex count {v_count})"
                )));
            }
            if !sharpness.is_finite() || !(0.0..=1.0).contains(&sharpness) {
                return Err(SubdError::InvalidSharpness { sharpness });
            }
        }
        Ok(())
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

fn validate_face(fi: usize, face: &[usize], vertices: &[[f64; 3]]) -> Result<(), SubdError> {
    if face.len() < 3 {
        return Err(SubdError::InvalidCage(format!(
            "face {fi} has {} vertices, expected >= 3",
            face.len()
        )));
    }
    let mut seen = BTreeSet::new();
    for &vi in face {
        if vi >= vertices.len() {
            return Err(SubdError::InvalidCage(format!(
                "face {fi} vertex index {vi} out of range (vertex count {})",
                vertices.len()
            )));
        }
        if !seen.insert(vi) {
            return Err(SubdError::InvalidCage(format!(
                "face {fi} contains duplicate vertex index {vi}"
            )));
        }
    }
    let area_vec = polygon_area_vector(face, vertices);
    if vec_norm(area_vec) < crate::tolerances::SINGULARITY_TOL {
        return Err(SubdError::InvalidCage(format!(
            "face {fi} is geometrically degenerate (zero area)"
        )));
    }
    Ok(())
}

fn polygon_area_vector(face: &[usize], vertices: &[[f64; 3]]) -> [f64; 3] {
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
