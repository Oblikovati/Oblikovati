// SPDX-License-Identifier: GPL-2.0-only
//! Tangent-continuous face chaining over evaluated Part B-Rep tessellation (#4432).

use crate::{DocumentFiles, Workspace, WorkspaceError, workspace_desktop::display_mesh_options};
use oblikovati_foundation::DatumFeatureId;
use oblikovati_part::{EvaluatedPart, NamedFaceMesh};
use std::collections::{BTreeSet, VecDeque};

/// Two face boundary vertices within this distance (cm) are treated as lying on a shared edge.
const SHARED_VERTEX_TOL_SQ: f64 = 1e-6; // (1e-3 cm)^2
/// Minimum cosine of the angle between unit normals for G1 tangency across a shared edge.
const TANGENT_NORMAL_COS: f64 = 0.99;

/// How [`Workspace::face_chain_with_mode`] expands a seed face selection (#4432).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceChainMode {
    /// G1 tangent-continuous faces of the same curvature class (planar vs curved).
    TangentSameClass,
    /// Shell tangent face chain: a planar seed returns itself only; a curved seed expands to all
    /// edge-adjacent G1 tangent-continuous faces (including tangent planar faces).
    ShellTangent,
    /// All edge-connected faces on the owning solid body regardless of dihedral angle.
    Connected,
}

impl<F: DocumentFiles> Workspace<F> {
    /// Expand face selections `items` (`face:<hex>`) to all G1 tangent-continuous faces of the
    /// same curvature class (planar vs curved) on the owning solid body.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.face_chain(&["face:00".into()]).is_err(), "no part is open");
    /// ```
    pub fn face_chain(&mut self, items: &[String]) -> Result<Vec<String>, WorkspaceError> {
        self.face_chain_with_mode(items, FaceChainMode::TangentSameClass)
    }

    /// Expand face selections `items` (`face:<hex>`) on the owning solid body using `mode`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{FaceChainMode, MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.face_chain_with_mode(&["face:00".into()], FaceChainMode::Connected).is_err());
    /// ```
    pub fn face_chain_with_mode(
        &mut self,
        items: &[String],
        mode: FaceChainMode,
    ) -> Result<Vec<String>, WorkspaceError> {
        let id = self.picked_part()?;
        let (evaluated, _) = self.part_with_result(id)?;
        expand_face_chain(&evaluated, items, mode)
    }
}

fn expand_face_chain(
    evaluated: &EvaluatedPart,
    items: &[String],
    mode: FaceChainMode,
) -> Result<Vec<String>, WorkspaceError> {
    let mut ordered = Vec::new();
    let mut seen = BTreeSet::new();
    for item in items {
        let key = decode_face_item(item)?;
        if seen.contains(&key) {
            continue;
        }
        let chain = single_face_chain(evaluated, &key, mode)?;
        for member in chain {
            if seen.insert(member.clone()) {
                ordered.push(format!("face:{}", encode_hex(&member)));
            }
        }
    }
    Ok(ordered)
}

fn single_face_chain(
    evaluated: &EvaluatedPart,
    seed: &[u8],
    mode: FaceChainMode,
) -> Result<Vec<Vec<u8>>, WorkspaceError> {
    let Some(slot) = find_owning_body_slot(evaluated, seed)? else {
        return Ok(vec![seed.to_vec()]);
    };
    let meshes = evaluated.tessellate_body(slot, display_mesh_options())?;
    let Some(seed_idx) = meshes.iter().position(|face| face.key.as_slice() == seed) else {
        return Ok(vec![seed.to_vec()]);
    };
    let is_planar: Vec<bool> = meshes
        .iter()
        .map(|face| evaluated.planar_face_frame(&face.key).is_some())
        .collect();
    let vertices: Vec<Vec<([f64; 3], [f64; 3])>> =
        meshes.iter().map(face_sample_vertices).collect();
    Ok(bfs_face_chain(&meshes, &is_planar, &vertices, seed_idx, mode))
}

fn find_owning_body_slot(
    evaluated: &EvaluatedPart,
    seed: &[u8],
) -> Result<Option<(DatumFeatureId, u32)>, WorkspaceError> {
    for slot in evaluated.live_body_slots() {
        let keys = evaluated.body_face_keys(slot)?;
        if keys.iter().any(|key| key.as_slice() == seed) {
            return Ok(Some(slot));
        }
    }
    Ok(None)
}

fn bfs_face_chain(
    meshes: &[NamedFaceMesh],
    is_planar: &[bool],
    vertices: &[Vec<([f64; 3], [f64; 3])>],
    seed_idx: usize,
    mode: FaceChainMode,
) -> Vec<Vec<u8>> {
    if mode == FaceChainMode::ShellTangent && is_planar[seed_idx] {
        return vec![meshes[seed_idx].key.clone()];
    }
    let mut visited = BTreeSet::from([seed_idx]);
    let mut queue = VecDeque::from([seed_idx]);
    let mut ordered = vec![meshes[seed_idx].key.clone()];
    while let Some(current) = queue.pop_front() {
        for (other, mesh) in meshes.iter().enumerate() {
            if is_chain_neighbor(is_planar, vertices, (seed_idx, current, other), &visited, mode) {
                visited.insert(other);
                queue.push_back(other);
                ordered.push(mesh.key.clone());
            }
        }
    }
    ordered
}

fn is_chain_neighbor(
    is_planar: &[bool],
    vertices: &[Vec<([f64; 3], [f64; 3])>],
    (seed, current, other): (usize, usize, usize),
    visited: &BTreeSet<usize>,
    mode: FaceChainMode,
) -> bool {
    if visited.contains(&other) {
        return false;
    }
    match mode {
        FaceChainMode::TangentSameClass => {
            is_planar[other] == is_planar[seed]
                && faces_share_tangent_edge(&vertices[current], &vertices[other])
        }
        FaceChainMode::ShellTangent => {
            faces_share_tangent_edge(&vertices[current], &vertices[other])
        }
        FaceChainMode::Connected => faces_share_edge(&vertices[current], &vertices[other]),
    }
}

/// True when two faces share at least two boundary vertices (an edge), regardless of dihedral angle.
fn faces_share_edge(a: &[([f64; 3], [f64; 3])], b: &[([f64; 3], [f64; 3])]) -> bool {
    let mut shared = 0usize;
    for &(pa, _) in a {
        if b.iter()
            .any(|(pb, _)| dist_sq(pa, *pb) <= SHARED_VERTEX_TOL_SQ)
        {
            shared += 1;
            if shared >= 2 {
                return true;
            }
        }
    }
    false
}

/// Collect unique `(position, unit_normal)` samples from a face's triangles.
fn face_sample_vertices(mesh: &NamedFaceMesh) -> Vec<([f64; 3], [f64; 3])> {
    let mut out: Vec<([f64; 3], [f64; 3])> = Vec::new();
    for (tri, norms) in mesh.triangles.iter().zip(mesh.normals.iter()) {
        for (&pos, &norm) in tri.iter().zip(norms.iter()) {
            let Some(unit) = normalize(norm) else {
                continue;
            };
            let duplicate = out
                .iter()
                .any(|(p, _)| dist_sq(*p, pos) <= SHARED_VERTEX_TOL_SQ);
            if !duplicate {
                out.push((pos, unit));
            }
        }
    }
    out
}

/// True when two faces share at least two boundary vertices with G1-matching normals.
fn faces_share_tangent_edge(a: &[([f64; 3], [f64; 3])], b: &[([f64; 3], [f64; 3])]) -> bool {
    let mut shared_tangent = 0usize;
    let mut shared_non_tangent = 0usize;
    for &(pa, na) in a {
        if let Some((_, nb)) = b
            .iter()
            .find(|(pb, _)| dist_sq(pa, *pb) <= SHARED_VERTEX_TOL_SQ)
        {
            if dot(na, *nb).abs() >= TANGENT_NORMAL_COS {
                shared_tangent += 1;
            } else {
                shared_non_tangent += 1;
            }
        }
    }
    shared_tangent >= 2 && shared_non_tangent == 0
}

fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalize(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = dot(v, v).sqrt();
    (len > 1e-12).then(|| [v[0] / len, v[1] / len, v[2] / len])
}

fn decode_face_item(item: &str) -> Result<Vec<u8>, WorkspaceError> {
    let (_, hex) = item.split_once(':').unwrap_or(("", item));
    if !hex.len().is_multiple_of(2) || hex.is_empty() {
        return Err(WorkspaceError::Invalid(format!(
            "face chain item {item:?}: expected hex-encoded face reference key"
        )));
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    let (pairs, _) = hex.as_bytes().as_chunks::<2>();
    for pair in pairs {
        let text = std::str::from_utf8(pair)
            .map_err(|e| WorkspaceError::Invalid(format!("face chain item {item:?}: {e}")))?;
        let byte = u8::from_str_radix(text, 16)
            .map_err(|e| WorkspaceError::Invalid(format!("face chain item {item:?}: {e}")))?;
        bytes.push(byte);
    }
    Ok(bytes)
}

fn encode_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

#[cfg(test)]
#[path = "workspace_face_chain_tests.rs"]
mod tests;
