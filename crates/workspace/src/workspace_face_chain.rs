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

/// How [`expand_face_chain`] expands a seed face selection (#4432).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FaceChainMode {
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
        self.expand_faces(items, FaceChainMode::TangentSameClass)
    }

    /// Expand Shell face selections: planar seeds stay single; curved seeds expand to G1-tangent
    /// neighbors including tangent planar faces.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.face_chain_shell(&["face:00".into()]).is_err());
    /// ```
    pub fn face_chain_shell(&mut self, items: &[String]) -> Result<Vec<String>, WorkspaceError> {
        self.expand_faces(items, FaceChainMode::ShellTangent)
    }

    /// Expand face selections to all edge-connected faces on the owning solid body (Mark, Unwrap).
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.face_chain_connected(&["face:00".into()]).is_err());
    /// ```
    pub fn face_chain_connected(
        &mut self,
        items: &[String],
    ) -> Result<Vec<String>, WorkspaceError> {
        self.expand_faces(items, FaceChainMode::Connected)
    }

    fn expand_faces(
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
    let (mut ordered, mut seen) = (Vec::new(), BTreeSet::new());
    for item in items {
        let key = decode_face_item(item)?;
        if seen.contains(&key) {
            continue;
        }
        for member in single_face_chain(evaluated, &key, mode)? {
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
    let planar: Vec<bool> = meshes
        .iter()
        .map(|f| evaluated.planar_face_frame(&f.key).is_some())
        .collect();
    let verts: Vec<_> = meshes.iter().map(face_sample_vertices).collect();
    Ok(bfs_face_chain(&meshes, &planar, &verts, (seed_idx, mode)))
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
    (seed, mode): (usize, FaceChainMode),
) -> Vec<Vec<u8>> {
    if mode == FaceChainMode::ShellTangent && is_planar[seed] {
        return vec![meshes[seed].key.clone()];
    }
    let (mut visited, mut queue) = (BTreeSet::from([seed]), VecDeque::from([seed]));
    let mut ordered = vec![meshes[seed].key.clone()];
    while let Some(cur) = queue.pop_front() {
        for other in next_neighbors(is_planar, vertices, (seed, cur), &visited, mode) {
            visited.insert(other);
            queue.push_back(other);
            ordered.push(meshes[other].key.clone());
        }
    }
    ordered
}

fn next_neighbors(
    is_planar: &[bool],
    verts: &[Vec<([f64; 3], [f64; 3])>],
    (seed, cur): (usize, usize),
    visited: &BTreeSet<usize>,
    mode: FaceChainMode,
) -> Vec<usize> {
    (0..is_planar.len())
        .filter(|&o| {
            !visited.contains(&o) && is_chain_neighbor(is_planar, verts, (seed, cur, o), mode)
        })
        .collect()
}

fn is_chain_neighbor(
    is_planar: &[bool],
    verts: &[Vec<([f64; 3], [f64; 3])>],
    (seed, cur, other): (usize, usize, usize),
    mode: FaceChainMode,
) -> bool {
    match mode {
        FaceChainMode::TangentSameClass => {
            is_planar[other] == is_planar[seed]
                && faces_share_tangent_edge(&verts[cur], &verts[other])
        }
        FaceChainMode::ShellTangent => faces_share_tangent_edge(&verts[cur], &verts[other]),
        FaceChainMode::Connected => faces_share_edge(&verts[cur], &verts[other]),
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
