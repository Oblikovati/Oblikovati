// SPDX-License-Identifier: GPL-2.0-only
//! Triangle mesh and 3D point-cloud data structures with Wavefront `.obj` and `.xyz` I/O
//! (Milestone M49 P4, #4258).

use super::MeshError;
use crate::surfacing::primary_surfaces::{vec_add, vec_cross, vec_norm, vec_normalize, vec_sub};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

/// Indexed 3D triangle mesh for hybrid surfacing and reverse-engineering workflows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TriangleMesh {
    pub vertices: Vec<[f64; 3]>,
    pub triangles: Vec<[usize; 3]>,
}

impl TriangleMesh {
    /// Construct and validate a triangle mesh from vertex coordinates and triangle indices.
    ///
    /// Example:
    /// ```ignore
    /// let mesh = TriangleMesh::new(vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], vec![[0, 1, 2]])?;
    /// ```ignore
    pub fn new(vertices: Vec<[f64; 3]>, triangles: Vec<[usize; 3]>) -> Result<Self, MeshError> {
        let mesh = Self {
            vertices,
            triangles,
        };
        mesh.validate()?;
        Ok(mesh)
    }

    /// Validate that all vertex coordinates are finite and all triangle indices are in bounds.
    ///
    /// Example: `mesh.validate()?;`
    pub fn validate(&self) -> Result<(), MeshError> {
        for (idx, v) in self.vertices.iter().enumerate() {
            if v.iter().any(|c| !c.is_finite()) {
                return Err(MeshError::InvalidMesh(format!(
                    "vertex {idx} has non-finite coordinate: {v:?}"
                )));
            }
        }
        let n = self.vertices.len();
        for (ti, tri) in self.triangles.iter().enumerate() {
            if tri.iter().any(|&vi| vi >= n) {
                return Err(MeshError::InvalidMesh(format!(
                    "triangle {ti} references out-of-bounds vertex {tri:?} (vertex count {n})"
                )));
            }
        }
        Ok(())
    }

    /// Compute total triangle surface area (sum of `0.5 * |(b - a) x (c - a)|`).
    ///
    /// Example: `let area = mesh.surface_area();`
    pub fn surface_area(&self) -> f64 {
        self.triangles
            .iter()
            .filter_map(|&[a, b, c]| {
                let pa = *self.vertices.get(a)?;
                let pb = *self.vertices.get(b)?;
                let pc = *self.vertices.get(c)?;
                Some(0.5 * vec_norm(vec_cross(vec_sub(pb, pa), vec_sub(pc, pa))))
            })
            .sum()
    }

    /// Compute axis-aligned bounding box `(min, max)`, or `None` if the mesh has no vertices.
    ///
    /// Example: `let (lo, hi) = mesh.bounding_box().unwrap();`
    pub fn bounding_box(&self) -> Option<([f64; 3], [f64; 3])> {
        let first = *self.vertices.first()?;
        let mut lo = first;
        let mut hi = first;
        for p in &self.vertices[1..] {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        Some((lo, hi))
    }

    /// Compute unit face normal for each triangle (`[0.0; 3]` for degenerate triangles).
    ///
    /// Example: `let normals = mesh.face_normals();`
    pub fn face_normals(&self) -> Vec<[f64; 3]> {
        self.triangles
            .iter()
            .map(|&[a, b, c]| triangle_normal(&self.vertices, a, b, c).unwrap_or([0.0; 3]))
            .collect()
    }

    /// Compute area-weighted unit vertex normals (`[0.0; 3]` for isolated/degenerate vertices).
    ///
    /// Example: `let v_normals = mesh.vertex_normals();`
    pub fn vertex_normals(&self) -> Vec<[f64; 3]> {
        let mut accum = vec![[0.0; 3]; self.vertices.len()];
        for &[a, b, c] in &self.triangles {
            let (Some(&pa), Some(&pb), Some(&pc)) = (
                self.vertices.get(a),
                self.vertices.get(b),
                self.vertices.get(c),
            ) else {
                continue;
            };
            let cross = vec_cross(vec_sub(pb, pa), vec_sub(pc, pa));
            accum[a] = vec_add(accum[a], cross);
            accum[b] = vec_add(accum[b], cross);
            accum[c] = vec_add(accum[c], cross);
        }
        accum
            .into_iter()
            .map(|n| vec_normalize(n).unwrap_or([0.0; 3]))
            .collect()
    }

    /// Parse a Wavefront `.obj` string into a `TriangleMesh`, fan-triangulating quads and N-gons.
    ///
    /// Example: `let mesh = TriangleMesh::from_obj_str("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n")?;`
    pub fn from_obj_str(input: &str) -> Result<Self, MeshError> {
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        for (idx, raw) in input.lines().enumerate() {
            let line_no = idx + 1;
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let mut parts = trimmed.split_whitespace();
            let Some(tag) = parts.next() else {
                continue;
            };
            match tag {
                "v" => vertices.push(parse_obj_vertex(parts, line_no)?),
                "f" => parse_obj_face(parts, vertices.len(), line_no, &mut triangles)?,
                _ => {}
            }
        }
        Self::new(vertices, triangles)
    }

    /// Serialize this triangle mesh to a deterministic Wavefront `.obj` string.
    ///
    /// Example: `let obj = mesh.to_obj_str();`
    pub fn to_obj_str(&self) -> String {
        let mut out = String::new();
        for v in &self.vertices {
            let _ = writeln!(out, "v {:.9} {:.9} {:.9}", v[0], v[1], v[2]);
        }
        for &[a, b, c] in &self.triangles {
            let _ = writeln!(out, "f {} {} {}", a + 1, b + 1, c + 1);
        }
        out
    }
}

/// 3D point cloud parsed from or serialized to ASCII `.xyz` scan files.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PointCloud3D {
    pub points: Vec<[f64; 3]>,
}

impl PointCloud3D {
    /// Construct and validate a 3D point cloud ensuring all coordinates are finite.
    ///
    /// Example: `let cloud = PointCloud3D::new(vec![[0.0, 0.0, 0.0], [1.0, 2.0, 3.0]])?;`
    pub fn new(points: Vec<[f64; 3]>) -> Result<Self, MeshError> {
        for (idx, p) in points.iter().enumerate() {
            if p.iter().any(|c| !c.is_finite()) {
                return Err(MeshError::InvalidXyz {
                    line: idx + 1,
                    message: format!("non-finite point coordinate: {p:?}"),
                });
            }
        }
        Ok(Self { points })
    }

    /// Compute axis-aligned bounding box `(min, max)`, or `None` if the cloud is empty.
    ///
    /// Example: `let bounds = cloud.bounding_box();`
    pub fn bounding_box(&self) -> Option<([f64; 3], [f64; 3])> {
        let first = *self.points.first()?;
        let mut lo = first;
        let mut hi = first;
        for p in &self.points[1..] {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        Some((lo, hi))
    }

    /// Parse an ASCII `.xyz` point cloud, ignoring blank lines and `#` comment lines.
    ///
    /// Example: `let cloud = PointCloud3D::from_xyz_str("# scan\n0.0 1.0 2.0\n")?;`
    pub fn from_xyz_str(input: &str) -> Result<Self, MeshError> {
        let mut points = Vec::new();
        for (idx, raw) in input.lines().enumerate() {
            let line_no = idx + 1;
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let tokens: Vec<&str> = trimmed
                .split(|c: char| c.is_whitespace() || c == ',')
                .filter(|s| !s.is_empty())
                .collect();
            if tokens.len() < 3 {
                return Err(MeshError::InvalidXyz {
                    line: line_no,
                    message: format!("expected at least 3 XYZ coordinates, got {}", tokens.len()),
                });
            }
            let x = parse_finite_xyz(tokens[0], "x", line_no)?;
            let y = parse_finite_xyz(tokens[1], "y", line_no)?;
            let z = parse_finite_xyz(tokens[2], "z", line_no)?;
            points.push([x, y, z]);
        }
        Ok(Self { points })
    }

    /// Serialize this point cloud to a deterministic ASCII `.xyz` string.
    ///
    /// Example: `let xyz = cloud.to_xyz_str();`
    pub fn to_xyz_str(&self) -> String {
        let mut out = String::new();
        for p in &self.points {
            let _ = writeln!(out, "{:.9} {:.9} {:.9}", p[0], p[1], p[2]);
        }
        out
    }
}

pub(crate) fn triangle_normal(
    vertices: &[[f64; 3]],
    a: usize,
    b: usize,
    c: usize,
) -> Option<[f64; 3]> {
    let pa = *vertices.get(a)?;
    let pb = *vertices.get(b)?;
    let pc = *vertices.get(c)?;
    vec_normalize(vec_cross(vec_sub(pb, pa), vec_sub(pc, pa)))
}

fn parse_obj_vertex<'a>(
    mut parts: impl Iterator<Item = &'a str>,
    line: usize,
) -> Result<[f64; 3], MeshError> {
    let mut coords = [0.0; 3];
    for (axis, slot) in coords.iter_mut().enumerate() {
        let tok = parts.next().ok_or_else(|| MeshError::InvalidObj {
            line,
            message: format!("vertex missing coordinate {axis}"),
        })?;
        let val: f64 = tok.parse().map_err(|_| MeshError::InvalidObj {
            line,
            message: format!("invalid float '{tok}'"),
        })?;
        if !val.is_finite() {
            return Err(MeshError::InvalidObj {
                line,
                message: format!("non-finite float '{tok}'"),
            });
        }
        *slot = val;
    }
    Ok(coords)
}

fn parse_obj_face<'a>(
    parts: impl Iterator<Item = &'a str>,
    vertex_count: usize,
    line: usize,
    out: &mut Vec<[usize; 3]>,
) -> Result<(), MeshError> {
    let mut indices = Vec::new();
    for tok in parts {
        let raw_idx = tok.split('/').next().unwrap_or("");
        let signed: isize = raw_idx.parse().map_err(|_| MeshError::InvalidObj {
            line,
            message: format!("invalid face vertex index '{tok}'"),
        })?;
        let resolved = resolve_obj_index(signed, vertex_count, line)?;
        indices.push(resolved);
    }
    if indices.len() < 3 {
        return Err(MeshError::InvalidObj {
            line,
            message: format!("face needs at least 3 vertices, got {}", indices.len()),
        });
    }
    for i in 1..(indices.len() - 1) {
        out.push([indices[0], indices[i], indices[i + 1]]);
    }
    Ok(())
}

fn resolve_obj_index(signed: isize, vertex_count: usize, line: usize) -> Result<usize, MeshError> {
    let idx = if signed > 0 {
        (signed - 1) as usize
    } else if signed < 0 {
        let abs = signed.unsigned_abs();
        vertex_count
            .checked_sub(abs)
            .ok_or_else(|| MeshError::InvalidObj {
                line,
                message: format!("relative index {signed} exceeds vertex count {vertex_count}"),
            })?
    } else {
        return Err(MeshError::InvalidObj {
            line,
            message: "OBJ vertex index 0 is invalid (1-based indexing)".into(),
        });
    };
    if idx >= vertex_count {
        return Err(MeshError::InvalidObj {
            line,
            message: format!("vertex index {signed} out of range for {vertex_count} vertices"),
        });
    }
    Ok(idx)
}

fn parse_finite_xyz(tok: &str, axis: &str, line: usize) -> Result<f64, MeshError> {
    let val: f64 = tok.parse().map_err(|_| MeshError::InvalidXyz {
        line,
        message: format!("invalid {axis} float '{tok}'"),
    })?;
    if !val.is_finite() {
        return Err(MeshError::InvalidXyz {
            line,
            message: format!("non-finite {axis} coordinate '{tok}'"),
        });
    }
    Ok(val)
}
