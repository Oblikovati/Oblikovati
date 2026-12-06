// SPDX-License-Identifier: GPL-2.0-only
//! SubD control cage representation, primitive generators, validation, and Wavefront `.obj` I/O
//! (Milestone M49 P4, #4257).

use super::{SubdError, canonical_edge};
use crate::surfacing::primary_surfaces::{vec_cross, vec_norm, vec_sub};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;
use std::fmt::Write as _;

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

    /// Create a centered axis-aligned box control cage (`[-w/2, w/2] x [-d/2, d/2] x [-h/2, h/2]`)
    /// with 8 vertices and 6 outward-oriented quad faces.
    ///
    /// Example: `let box_cage = SubdCage::box_cage(4.0, 4.0, 4.0)?;`
    pub fn box_cage(w: f64, d: f64, h: f64) -> Result<Self, SubdError> {
        validate_positive_dim("width", w)?;
        validate_positive_dim("depth", d)?;
        validate_positive_dim("height", h)?;
        let (hx, hy, hz) = (0.5 * w, 0.5 * d, 0.5 * h);
        let vertices = vec![
            [-hx, -hy, -hz], // 0
            [hx, -hy, -hz],  // 1
            [hx, hy, -hz],   // 2
            [-hx, hy, -hz],  // 3
            [-hx, -hy, hz],  // 4
            [hx, -hy, hz],   // 5
            [hx, hy, hz],    // 6
            [-hx, hy, hz],   // 7
        ];
        // Outward-facing CCW quad loops for every side.
        let faces = vec![
            vec![0, 3, 2, 1], // -Z bottom
            vec![4, 5, 6, 7], // +Z top
            vec![0, 1, 5, 4], // -Y front
            vec![2, 3, 7, 6], // +Y back
            vec![0, 4, 7, 3], // -X left
            vec![1, 2, 6, 5], // +X right
        ];
        Self::new(vertices, faces)
    }

    /// Create an open planar quad grid on `z = 0` centered at the origin with `nx * ny` quads
    /// oriented toward `+Z`.
    ///
    /// Example: `let grid = SubdCage::plane_grid(4, 4, 8.0, 8.0)?;`
    pub fn plane_grid(nx: usize, ny: usize, w: f64, d: f64) -> Result<Self, SubdError> {
        if nx == 0 || ny == 0 {
            return Err(SubdError::InvalidCage(format!(
                "plane_grid subdivisions must be >= 1, got nx={nx}, ny={ny}"
            )));
        }
        validate_positive_dim("width", w)?;
        validate_positive_dim("depth", d)?;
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

    /// Create an open tubular quad cylinder cage aligned along the Z axis (`[-height/2, height/2]`).
    ///
    /// Example: `let cyl = SubdCage::cylinder_cage(2.0, 6.0, 8, 3)?;`
    pub fn cylinder_cage(
        radius: f64,
        height: f64,
        radial_segs: usize,
        height_segs: usize,
    ) -> Result<Self, SubdError> {
        validate_positive_dim("radius", radius)?;
        validate_positive_dim("height", height)?;
        if radial_segs < 3 {
            return Err(SubdError::InvalidCage(format!(
                "cylinder_cage radial_segs must be >= 3, got {radial_segs}"
            )));
        }
        if height_segs == 0 {
            return Err(SubdError::InvalidCage(
                "cylinder_cage height_segs must be >= 1, got 0".into(),
            ));
        }
        let mut vertices = Vec::with_capacity((height_segs + 1) * radial_segs);
        for iz in 0..=height_segs {
            let z = -0.5 * height + height * (iz as f64 / height_segs as f64);
            for ir in 0..radial_segs {
                let angle = TAU * (ir as f64 / radial_segs as f64);
                vertices.push([radius * angle.cos(), radius * angle.sin(), z]);
            }
        }
        let mut faces = Vec::with_capacity(height_segs * radial_segs);
        for iz in 0..height_segs {
            let row0 = iz * radial_segs;
            let row1 = (iz + 1) * radial_segs;
            for ir in 0..radial_segs {
                let next = (ir + 1) % radial_segs;
                faces.push(vec![row0 + ir, row0 + next, row1 + next, row1 + ir]);
            }
        }
        Self::new(vertices, faces)
    }

    /// Parse a Wavefront `.obj` string into a validated `SubdCage`, preserving `# crease v0 v1 s`
    /// and `# vcrease v s` metadata.
    ///
    /// Example: `let cage = SubdCage::from_obj_str(&obj_text)?;`
    pub fn from_obj_str(input: &str) -> Result<Self, SubdError> {
        let mut vertices = Vec::new();
        let mut faces = Vec::new();
        let mut edge_creases = BTreeMap::new();
        let mut vertex_creases = BTreeMap::new();

        for (idx, raw_line) in input.lines().enumerate() {
            let line_no = idx + 1;
            let line = raw_line.trim();
            if line.is_empty() {
                continue;
            }
            if let Some(rest) = line.strip_prefix('#') {
                parse_comment_metadata(
                    rest.trim(),
                    line_no,
                    &mut edge_creases,
                    &mut vertex_creases,
                )?;
                continue;
            }
            let mut parts = line.split_whitespace();
            let Some(tag) = parts.next() else {
                continue;
            };
            match tag {
                "v" => vertices.push(parse_obj_vertex(parts, line_no)?),
                "f" => faces.push(parse_obj_face(parts, vertices.len(), line_no)?),
                "vn" | "vt" | "o" | "g" | "s" | "mtllib" | "usemtl" => {}
                other => {
                    return Err(SubdError::InvalidObj {
                        line: line_no,
                        message: format!("unsupported OBJ directive '{other}'"),
                    });
                }
            }
        }
        if vertices.is_empty() {
            return Err(SubdError::InvalidObj {
                line: 1,
                message: "OBJ contains no vertices".into(),
            });
        }
        if faces.is_empty() {
            return Err(SubdError::InvalidObj {
                line: 1,
                message: "OBJ contains no faces".into(),
            });
        }
        let cage = Self {
            vertices,
            faces,
            edge_creases,
            vertex_creases,
        };
        cage.validate()?;
        Ok(cage)
    }

    /// Serialize this `SubdCage` to Wavefront `.obj` text, including `# crease` and `# vcrease`
    /// metadata comments.
    ///
    /// Example: `let text = cage.to_obj_str();`
    pub fn to_obj_str(&self) -> String {
        let mut out = String::new();
        for v in &self.vertices {
            let _ = writeln!(out, "v {:.6} {:.6} {:.6}", v[0], v[1], v[2]);
        }
        for face in &self.faces {
            out.push('f');
            for &vi in face {
                let _ = write!(out, " {}", vi + 1);
            }
            out.push('\n');
        }
        for (&(v0, v1), &sharpness) in &self.edge_creases {
            let (a, b) = canonical_edge(v0, v1);
            let _ = writeln!(out, "# crease {a} {b} {sharpness:.6}");
        }
        for (&v, &sharpness) in &self.vertex_creases {
            let _ = writeln!(out, "# vcrease {v} {sharpness:.6}");
        }
        out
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

    /// Compute the area-weighted Newell unit normal for face `face_idx`.
    pub fn face_normal(&self, face_idx: usize) -> Result<[f64; 3], SubdError> {
        let face = self
            .faces
            .get(face_idx)
            .ok_or(SubdError::InvalidFaceIndex {
                face_idx,
                face_count: self.faces.len(),
            })?;
        let n = polygon_area_vector(face, &self.vertices);
        let len = vec_norm(n);
        if len < crate::tolerances::SINGULARITY_TOL {
            return Err(SubdError::InvalidCage(format!(
                "face {face_idx} is degenerate (zero area)"
            )));
        }
        Ok([n[0] / len, n[1] / len, n[2] / len])
    }
}

fn validate_positive_dim(name: &str, value: f64) -> Result<(), SubdError> {
    if !value.is_finite() || value <= crate::tolerances::DIRECTION_TOL {
        return Err(SubdError::InvalidCage(format!(
            "{name} must be finite and positive, got {value}"
        )));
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

fn parse_obj_vertex<'a>(
    mut parts: impl Iterator<Item = &'a str>,
    line: usize,
) -> Result<[f64; 3], SubdError> {
    let x = parse_f64_token(parts.next(), line, "vertex x")?;
    let y = parse_f64_token(parts.next(), line, "vertex y")?;
    let z = parse_f64_token(parts.next(), line, "vertex z")?;
    if !x.is_finite() || !y.is_finite() || !z.is_finite() {
        return Err(SubdError::InvalidObj {
            line,
            message: "vertex coordinates must be finite".into(),
        });
    }
    Ok([x, y, z])
}

fn parse_obj_face<'a>(
    parts: impl Iterator<Item = &'a str>,
    vertex_count: usize,
    line: usize,
) -> Result<Vec<usize>, SubdError> {
    let mut face = Vec::new();
    for tok in parts {
        let v_part = tok.split('/').next().unwrap_or("");
        let raw: isize = v_part.parse().map_err(|_| SubdError::InvalidObj {
            line,
            message: format!("malformed face vertex index '{tok}'"),
        })?;
        let idx = if raw > 0 {
            (raw - 1) as usize
        } else if raw < 0 {
            let resolved = vertex_count as isize + raw;
            if resolved < 0 {
                return Err(SubdError::InvalidObj {
                    line,
                    message: format!("relative face index {raw} out of bounds"),
                });
            }
            resolved as usize
        } else {
            return Err(SubdError::InvalidObj {
                line,
                message: "OBJ face vertex index 0 is invalid (1-based)".into(),
            });
        };
        if idx >= vertex_count {
            return Err(SubdError::InvalidObj {
                line,
                message: format!(
                    "face vertex index {raw} out of range (only {vertex_count} vertices defined)"
                ),
            });
        }
        face.push(idx);
    }
    if face.len() < 3 {
        return Err(SubdError::InvalidObj {
            line,
            message: format!("face needs at least 3 vertices, got {}", face.len()),
        });
    }
    Ok(face)
}

fn parse_comment_metadata(
    comment: &str,
    line: usize,
    edge_creases: &mut BTreeMap<(usize, usize), f64>,
    vertex_creases: &mut BTreeMap<usize, f64>,
) -> Result<(), SubdError> {
    let mut parts = comment.split_whitespace();
    let Some(kind) = parts.next() else {
        return Ok(());
    };
    match kind {
        "crease" => {
            let v0 = parse_usize_token(parts.next(), line, "crease v0")?;
            let v1 = parse_usize_token(parts.next(), line, "crease v1")?;
            let sharpness = parse_f64_token(parts.next(), line, "crease sharpness")?;
            if !sharpness.is_finite() || !(0.0..=1.0).contains(&sharpness) {
                return Err(SubdError::InvalidObj {
                    line,
                    message: format!("crease sharpness {sharpness} must be in [0.0, 1.0]"),
                });
            }
            if sharpness > 0.0 {
                edge_creases.insert(canonical_edge(v0, v1), sharpness);
            }
        }
        "vcrease" => {
            let v = parse_usize_token(parts.next(), line, "vcrease vertex")?;
            let sharpness = parse_f64_token(parts.next(), line, "vcrease sharpness")?;
            if !sharpness.is_finite() || !(0.0..=1.0).contains(&sharpness) {
                return Err(SubdError::InvalidObj {
                    line,
                    message: format!("vcrease sharpness {sharpness} must be in [0.0, 1.0]"),
                });
            }
            if sharpness > 0.0 {
                vertex_creases.insert(v, sharpness);
            }
        }
        _ => {}
    }
    Ok(())
}

fn parse_f64_token(tok: Option<&str>, line: usize, label: &str) -> Result<f64, SubdError> {
    let raw = tok.ok_or_else(|| SubdError::InvalidObj {
        line,
        message: format!("missing {label}"),
    })?;
    raw.parse::<f64>().map_err(|_| SubdError::InvalidObj {
        line,
        message: format!("invalid float '{raw}' for {label}"),
    })
}

fn parse_usize_token(tok: Option<&str>, line: usize, label: &str) -> Result<usize, SubdError> {
    let raw = tok.ok_or_else(|| SubdError::InvalidObj {
        line,
        message: format!("missing {label}"),
    })?;
    raw.parse::<usize>().map_err(|_| SubdError::InvalidObj {
        line,
        message: format!("invalid integer '{raw}' for {label}"),
    })
}
