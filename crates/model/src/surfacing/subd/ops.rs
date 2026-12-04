// SPDX-License-Identifier: GPL-2.0-only
//! Direct SubD control-cage modeling operations: extrude face, set edge crease, bridge faces,
//! and delete face (Milestone M49 P4, #4257).

use super::{SubdCage, SubdError, canonical_edge};
use crate::surfacing::primary_surfaces::{vec_add, vec_norm, vec_sub};
use std::collections::{BTreeMap, BTreeSet};

/// Extrude `face_idx` along `offset`, replacing the face with its offset copy and inserting
/// manifold side quads around its perimeter.
///
/// Example: `let extruded = subd_extrude_face(&box_cage, 1, [0.0, 0.0, 2.0])?;`
pub fn subd_extrude_face(
    cage: &SubdCage,
    face_idx: usize,
    offset: [f64; 3],
) -> Result<SubdCage, SubdError> {
    cage.validate()?;
    if offset.iter().any(|c| !c.is_finite()) || vec_norm(offset) < 1e-12 {
        return Err(SubdError::InvalidCage(format!(
            "extrude offset must be finite and non-zero, got {offset:?}"
        )));
    }
    let orig_face = cage
        .faces
        .get(face_idx)
        .ok_or(SubdError::InvalidFaceIndex {
            face_idx,
            face_count: cage.faces.len(),
        })?
        .clone();

    let mut next = cage.clone();
    let base_idx = next.vertices.len();
    let k = orig_face.len();
    let mut new_face = Vec::with_capacity(k);
    for (i, &vi) in orig_face.iter().enumerate() {
        next.vertices.push(vec_add(cage.vertices[vi], offset));
        new_face.push(base_idx + i);
    }

    next.faces[face_idx] = new_face.clone();
    for i in 0..k {
        let j = (i + 1) % k;
        next.faces
            .push(vec![orig_face[i], orig_face[j], new_face[j], new_face[i]]);
    }
    next.validate()?;
    Ok(next)
}

/// Set or clear the crease sharpness (`0.0..=1.0`) of undirected edge `(v0, v1)`.
///
/// Example: `let creased = subd_set_edge_crease(&cage, 0, 1, 1.0)?;`
pub fn subd_set_edge_crease(
    cage: &SubdCage,
    v0: usize,
    v1: usize,
    sharpness: f64,
) -> Result<SubdCage, SubdError> {
    cage.validate()?;
    if !sharpness.is_finite() || !(0.0..=1.0).contains(&sharpness) {
        return Err(SubdError::InvalidSharpness { sharpness });
    }
    let key = canonical_edge(v0, v1);
    if !cage_has_edge(cage, key) {
        return Err(SubdError::InvalidEdge { v0, v1 });
    }
    let mut next = cage.clone();
    if sharpness == 0.0 {
        next.edge_creases.remove(&key);
    } else {
        next.edge_creases.insert(key, sharpness);
    }
    Ok(next)
}

/// Bridge two disjoint faces with matching vertex counts by removing both faces and connecting
/// their boundary loops with minimum-twist quad faces.
///
/// Example: `let bridged = subd_bridge_faces(&two_boxes, 1, 6)?;`
pub fn subd_bridge_faces(
    cage: &SubdCage,
    face_a: usize,
    face_b: usize,
) -> Result<SubdCage, SubdError> {
    cage.validate()?;
    let face_count = cage.faces.len();
    if face_a >= face_count {
        return Err(SubdError::InvalidFaceIndex {
            face_idx: face_a,
            face_count,
        });
    }
    if face_b >= face_count {
        return Err(SubdError::InvalidFaceIndex {
            face_idx: face_b,
            face_count,
        });
    }
    if face_a == face_b {
        return Err(SubdError::IncompatibleBridge(format!(
            "cannot bridge face {face_a} with itself"
        )));
    }
    let loop_a = &cage.faces[face_a];
    let loop_b = &cage.faces[face_b];
    if loop_a.len() != loop_b.len() {
        return Err(SubdError::IncompatibleBridge(format!(
            "face {face_a} has {} vertices while face {face_b} has {}",
            loop_a.len(),
            loop_b.len()
        )));
    }
    let set_a: BTreeSet<usize> = loop_a.iter().copied().collect();
    if loop_b.iter().any(|v| set_a.contains(v)) {
        return Err(SubdError::IncompatibleBridge(
            "bridged faces must be vertex-disjoint".into(),
        ));
    }

    // Reverse loop_b so the bridge quads keep consistent outward orientation, then choose
    // the cyclic shift minimizing total paired chord length to avoid twist.
    let mut rev_b = loop_b.clone();
    rev_b.reverse();
    let k = loop_a.len();
    let best_shift = (0..k)
        .min_by(|&s1, &s2| {
            let d1 = bridge_pairing_cost(loop_a, &rev_b, s1, &cage.vertices);
            let d2 = bridge_pairing_cost(loop_a, &rev_b, s2, &cage.vertices);
            d1.total_cmp(&d2)
        })
        .unwrap_or(0);

    let mut next = cage.clone();
    let (hi, lo) = if face_a > face_b {
        (face_a, face_b)
    } else {
        (face_b, face_a)
    };
    next.faces.remove(hi);
    next.faces.remove(lo);

    for i in 0..k {
        let j = (i + 1) % k;
        let bi = rev_b[(i + best_shift) % k];
        let bj = rev_b[(j + best_shift) % k];
        next.faces.push(vec![loop_a[i], loop_a[j], bj, bi]);
    }
    prune_orphaned_edge_creases(&mut next);
    next.validate()?;
    Ok(next)
}

/// Delete `face_idx` from the cage, compacting any orphaned vertices and remapping creases.
///
/// Example: `let open_box = subd_delete_face(&box_cage, 1)?;`
pub fn subd_delete_face(cage: &SubdCage, face_idx: usize) -> Result<SubdCage, SubdError> {
    cage.validate()?;
    let face_count = cage.faces.len();
    if face_idx >= face_count {
        return Err(SubdError::InvalidFaceIndex {
            face_idx,
            face_count,
        });
    }
    if face_count <= 1 {
        return Err(SubdError::InvalidCage(
            "cannot delete the only remaining face in a SubD cage".into(),
        ));
    }
    let mut remaining_faces = cage.faces.clone();
    remaining_faces.remove(face_idx);

    let mut used = BTreeSet::new();
    for face in &remaining_faces {
        used.extend(face.iter().copied());
    }
    let mut remap = BTreeMap::new();
    let mut new_vertices = Vec::with_capacity(used.len());
    for old_vi in used {
        let new_vi = new_vertices.len();
        remap.insert(old_vi, new_vi);
        new_vertices.push(cage.vertices[old_vi]);
    }
    for face in &mut remaining_faces {
        for vi in face.iter_mut() {
            *vi = remap[vi];
        }
    }

    let mut next = SubdCage {
        vertices: new_vertices,
        faces: remaining_faces,
        edge_creases: BTreeMap::new(),
        vertex_creases: BTreeMap::new(),
    };
    for (&(a, b), &s) in &cage.edge_creases {
        if let (Some(&na), Some(&nb)) = (remap.get(&a), remap.get(&b)) {
            let key = canonical_edge(na, nb);
            if cage_has_edge(&next, key) {
                next.edge_creases.insert(key, s);
            }
        }
    }
    for (&v, &s) in &cage.vertex_creases {
        if let Some(&nv) = remap.get(&v) {
            next.vertex_creases.insert(nv, s);
        }
    }
    next.validate()?;
    Ok(next)
}

fn cage_has_edge(cage: &SubdCage, target: (usize, usize)) -> bool {
    for face in &cage.faces {
        let k = face.len();
        for i in 0..k {
            if canonical_edge(face[i], face[(i + 1) % k]) == target {
                return true;
            }
        }
    }
    false
}

fn prune_orphaned_edge_creases(cage: &mut SubdCage) {
    let mut existing = BTreeSet::new();
    for face in &cage.faces {
        let k = face.len();
        for i in 0..k {
            existing.insert(canonical_edge(face[i], face[(i + 1) % k]));
        }
    }
    cage.edge_creases.retain(|edge, _| existing.contains(edge));
}

fn bridge_pairing_cost(
    loop_a: &[usize],
    rev_b: &[usize],
    shift: usize,
    vertices: &[[f64; 3]],
) -> f64 {
    let k = loop_a.len();
    (0..k)
        .map(|i| {
            let d = vec_sub(vertices[loop_a[i]], vertices[rev_b[(i + shift) % k]]);
            d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
        })
        .sum()
}
