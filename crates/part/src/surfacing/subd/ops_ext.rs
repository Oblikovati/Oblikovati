// SPDX-License-Identifier: GPL-2.0-only
//! Extended SubD control-cage modeling operations: bevel edge, fill hole, extract faces,
//! thicken shell, and topological model checker (Milestone M49 Step 6B-3, #4257).

pub use super::primitives_ext::{subd_revolve, subd_sphere_cage, subd_torus_cage};
use super::{SubdCage, SubdError, canonical_edge};
use crate::surfacing::primary_surfaces::{
    vec_add, vec_cross, vec_dist, vec_norm, vec_normalize, vec_scale, vec_sub,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Topological and geometric health report for a `SubdCage`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubdModelCheckReport {
    /// Undirected edges shared by more than 2 faces.
    pub non_manifold_edges: Vec<(usize, usize)>,
    /// Undirected edges belonging to only 1 face.
    pub open_boundary_edges: Vec<(usize, usize)>,
    /// Used vertices with valence != 4 as `(vertex_idx, valence)`.
    pub extraordinary_vertices: Vec<(usize, usize)>,
    /// Face indices with fewer than 3 vertices, duplicate/out-of-bounds indices, or near-zero area.
    pub degenerate_faces: Vec<usize>,
    /// True when the cage has faces, zero degenerate faces, zero non-manifold edges, and zero open boundaries.
    pub is_watertight: bool,
}

/// Bevel undirected edge `(v0, v1)` by `width`, replacing the sharp edge with a clean quad strip.
///
/// Example: `let beveled = subd_bevel_edge(&box_cage, 4, 5, 0.4)?;`
pub fn subd_bevel_edge(
    cage: &SubdCage,
    v0: usize,
    v1: usize,
    width: f64,
) -> Result<SubdCage, SubdError> {
    cage.validate()?;
    if !width.is_finite() || width <= crate::tolerances::DIRECTION_TOL {
        return Err(SubdError::InvalidCage(format!(
            "bevel width must be finite and positive, got {width}"
        )));
    }
    let key = canonical_edge(v0, v1);
    let mut incident: Vec<(usize, usize, usize, usize)> = Vec::new();
    for (fi, face) in cage.faces.iter().enumerate() {
        let k = face.len();
        for i in 0..k {
            let a = face[i];
            let b = face[(i + 1) % k];
            if canonical_edge(a, b) == key {
                incident.push((fi, i, a, b));
                break;
            }
        }
    }
    if incident.is_empty() {
        return Err(SubdError::InvalidEdge { v0, v1 });
    }
    if incident.len() > 2 {
        return Err(SubdError::InvalidCage(format!(
            "cannot bevel non-manifold edge ({v0}, {v1}) with {} incident faces",
            incident.len()
        )));
    }

    let mut verts = cage.vertices.clone();
    let mut faces = cage.faces.clone();

    if incident.len() == 1 {
        let (fi, pos, a, b) = incident[0];
        let k = faces[fi].len();
        let prev_a = faces[fi][(pos + k - 1) % k];
        let next_b = faces[fi][(pos + 2) % k];
        let a_new = push_offset_vertex(&mut verts, a, prev_a, width);
        let b_new = push_offset_vertex(&mut verts, b, next_b, width);
        faces[fi][pos] = a_new;
        faces[fi][(pos + 1) % k] = b_new;
        faces.push(vec![b_new, a_new, a, b]);
        return compact_and_build(verts, faces, cage);
    }

    let (fa, pos_a, a0, a1) = incident[0];
    let (fb, pos_b, b0_raw, b1_raw) = incident[1];
    let (b1, b0) = if b0_raw == a1 && b1_raw == a0 {
        (b0_raw, b1_raw)
    } else {
        return Err(SubdError::InvalidCage(format!(
            "edge ({v0}, {v1}) has inconsistent face winding between faces {fa} and {fb}"
        )));
    };

    let ka = faces[fa].len();
    let prev_a0 = faces[fa][(pos_a + ka - 1) % ka];
    let next_a1 = faces[fa][(pos_a + 2) % ka];
    let va0 = push_offset_vertex(&mut verts, a0, prev_a0, width);
    let va1 = push_offset_vertex(&mut verts, a1, next_a1, width);
    faces[fa][pos_a] = va0;
    faces[fa][(pos_a + 1) % ka] = va1;

    let kb = faces[fb].len();
    let prev_b1 = faces[fb][(pos_b + kb - 1) % kb];
    let next_b0 = faces[fb][(pos_b + 2) % kb];
    let vb1 = push_offset_vertex(&mut verts, b1, prev_b1, width);
    let vb0 = push_offset_vertex(&mut verts, b0, next_b0, width);
    faces[fb][pos_b] = vb1;
    faces[fb][(pos_b + 1) % kb] = vb0;

    faces.push(vec![va1, va0, vb0, vb1]);
    stitch_bevel_endpoint(&mut faces, fa, fb, a0, prev_a0, next_b0, va0, vb0);
    stitch_bevel_endpoint(&mut faces, fb, fa, a1, prev_b1, next_a1, vb1, va1);

    compact_and_build(verts, faces, cage)
}

/// Detect all open boundary loops on `cage` and fill each closed loop with a clean face.
///
/// Example: `let closed = subd_fill_hole(&open_box)?;`
pub fn subd_fill_hole(cage: &SubdCage) -> Result<SubdCage, SubdError> {
    cage.validate()?;
    let edge_counts = count_cage_edges(&cage.faces);
    let mut next_map: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for face in &cage.faces {
        let k = face.len();
        for i in 0..k {
            let u = face[i];
            let v = face[(i + 1) % k];
            if edge_counts.get(&canonical_edge(u, v)) == Some(&1) {
                next_map.entry(v).or_default().push(u);
            }
        }
    }
    if next_map.is_empty() {
        return Ok(cage.clone());
    }

    let mut visited: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut next = cage.clone();
    let starts: Vec<usize> = next_map.keys().copied().collect();
    for start in starts {
        let Some(targets) = next_map.get(&start) else {
            continue;
        };
        for &first_next in targets {
            if visited.contains(&(start, first_next)) {
                continue;
            }
            if let Some(loop_verts) =
                trace_directed_loop(start, first_next, &next_map, &mut visited)
            {
                next.faces.push(loop_verts);
            }
        }
    }
    next.validate()?;
    Ok(next)
}

/// Detach `face_indices` into a new compacted `SubdCage`, preserving applicable creases.
///
/// Example: `let subset = subd_extract_faces(&box_cage, &[0, 1])?;`
pub fn subd_extract_faces(cage: &SubdCage, face_indices: &[usize]) -> Result<SubdCage, SubdError> {
    cage.validate()?;
    if face_indices.is_empty() {
        return Err(SubdError::InvalidCage(
            "subd_extract_faces requires at least one face index".into(),
        ));
    }
    let face_count = cage.faces.len();
    let mut seen = BTreeSet::new();
    let mut selected_faces = Vec::with_capacity(face_indices.len());
    for &fi in face_indices {
        if fi >= face_count {
            return Err(SubdError::InvalidFaceIndex {
                face_idx: fi,
                face_count,
            });
        }
        if seen.insert(fi) {
            selected_faces.push(cage.faces[fi].clone());
        }
    }
    compact_and_build(cage.vertices.clone(), selected_faces, cage)
}

/// Offset an open `SubdCage` along area-weighted vertex normals by `thickness` and stitch
/// open boundary loops with rim quads to form a closed shell.
///
/// Example: `let solid_cage = subd_thicken(&plane_grid, 0.5)?;`
pub fn subd_thicken(cage: &SubdCage, thickness: f64) -> Result<SubdCage, SubdError> {
    cage.validate()?;
    if !thickness.is_finite() || thickness.abs() <= crate::tolerances::DIRECTION_TOL {
        return Err(SubdError::InvalidCage(format!(
            "thicken thickness must be finite and non-zero, got {thickness}"
        )));
    }
    let n = cage.vertices.len();
    let normals = compute_vertex_normals(cage);
    let mut vertices = Vec::with_capacity(2 * n);
    vertices.extend_from_slice(&cage.vertices);
    for (p, norm) in cage.vertices.iter().zip(normals.iter()) {
        vertices.push(vec_add(*p, vec_scale(*norm, thickness)));
    }

    let edge_counts = count_cage_edges(&cage.faces);
    let mut faces = Vec::with_capacity(cage.faces.len() * 2 + edge_counts.len());
    for face in &cage.faces {
        let mut orig = face.clone();
        let mut offset: Vec<usize> = face.iter().map(|&v| v + n).collect();
        if thickness > 0.0 {
            orig.reverse();
        } else {
            offset.reverse();
        }
        faces.push(orig);
        faces.push(offset);
    }

    for face in &cage.faces {
        let k = face.len();
        for i in 0..k {
            let u = face[i];
            let v = face[(i + 1) % k];
            if edge_counts.get(&canonical_edge(u, v)) == Some(&1) {
                if thickness > 0.0 {
                    faces.push(vec![u, v, v + n, u + n]);
                } else {
                    faces.push(vec![u + n, v + n, v, u]);
                }
            }
        }
    }

    SubdCage::new(vertices, faces)
}

/// Inspect a `SubdCage` for non-manifold edges, open boundaries, extraordinary vertices,
/// degenerate faces, and watertightness.
///
/// Example: `let report = subd_check_model(&box_cage);`
pub fn subd_check_model(cage: &SubdCage) -> SubdModelCheckReport {
    let mut edge_counts: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut vertex_neighbors: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    let mut degenerate_faces = Vec::new();
    let v_count = cage.vertices.len();

    for (fi, face) in cage.faces.iter().enumerate() {
        let mut unique = BTreeSet::new();
        let valid_indices =
            face.len() >= 3 && face.iter().all(|&vi| vi < v_count && unique.insert(vi));
        if !valid_indices
            || face_area_norm(face, &cage.vertices) < crate::tolerances::SINGULARITY_TOL
        {
            degenerate_faces.push(fi);
        }
        if face.len() >= 2 {
            let k = face.len();
            for i in 0..k {
                let u = face[i];
                let v = face[(i + 1) % k];
                if u != v && u < v_count && v < v_count {
                    *edge_counts.entry(canonical_edge(u, v)).or_insert(0) += 1;
                    vertex_neighbors.entry(u).or_default().insert(v);
                    vertex_neighbors.entry(v).or_default().insert(u);
                }
            }
        }
    }

    let mut non_manifold_edges = Vec::new();
    let mut open_boundary_edges = Vec::new();
    for (edge, count) in edge_counts {
        if count > 2 {
            non_manifold_edges.push(edge);
        } else if count == 1 {
            open_boundary_edges.push(edge);
        }
    }

    let extraordinary_vertices: Vec<(usize, usize)> = vertex_neighbors
        .into_iter()
        .filter_map(|(v, nbs)| {
            let valence = nbs.len();
            (valence != 4).then_some((v, valence))
        })
        .collect();

    let is_watertight = !cage.faces.is_empty()
        && degenerate_faces.is_empty()
        && non_manifold_edges.is_empty()
        && open_boundary_edges.is_empty();

    SubdModelCheckReport {
        non_manifold_edges,
        open_boundary_edges,
        extraordinary_vertices,
        degenerate_faces,
        is_watertight,
    }
}

fn push_offset_vertex(verts: &mut Vec<[f64; 3]>, v: usize, neighbor: usize, width: f64) -> usize {
    let p = verts[v];
    let q = verts[neighbor];
    let step = width.min(0.45 * vec_dist(p, q));
    let dir = vec_normalize(vec_sub(q, p)).unwrap_or([0.0; 3]);
    let idx = verts.len();
    verts.push(vec_add(p, vec_scale(dir, step)));
    idx
}

#[allow(clippy::too_many_arguments)]
fn stitch_bevel_endpoint(
    faces: &mut Vec<Vec<usize>>,
    fa: usize,
    fb: usize,
    v_orig: usize,
    nb_a: usize,
    nb_b: usize,
    v_a: usize,
    v_b: usize,
) {
    let mut single_bridge = false;
    for (fi, face) in faces.iter_mut().enumerate() {
        if fi == fa || fi == fb {
            continue;
        }
        let Some(pos) = face.iter().position(|&v| v == v_orig) else {
            continue;
        };
        let k = face.len();
        let prev = face[(pos + k - 1) % k];
        let next = face[(pos + 1) % k];
        if prev == nb_b && next == nb_a {
            face[pos] = v_b;
            face.insert(pos + 1, v_a);
            single_bridge = true;
        } else if next == nb_a {
            face.insert(pos + 1, v_a);
        } else if prev == nb_b {
            face.insert(pos, v_b);
        }
    }
    if !single_bridge {
        faces.push(vec![v_orig, v_b, v_a]);
    }
}

fn compact_and_build(
    vertices: Vec<[f64; 3]>,
    mut faces: Vec<Vec<usize>>,
    source: &SubdCage,
) -> Result<SubdCage, SubdError> {
    let mut used = BTreeSet::new();
    for face in &faces {
        used.extend(face.iter().copied());
    }
    let mut remap = BTreeMap::new();
    let mut new_verts = Vec::with_capacity(used.len());
    for old_vi in used {
        let new_vi = new_verts.len();
        remap.insert(old_vi, new_vi);
        new_verts.push(vertices[old_vi]);
    }
    for face in &mut faces {
        for vi in face.iter_mut() {
            *vi = remap[vi];
        }
    }
    let mut existing_edges = BTreeSet::new();
    for face in &faces {
        let k = face.len();
        for i in 0..k {
            existing_edges.insert(canonical_edge(face[i], face[(i + 1) % k]));
        }
    }
    let mut edge_creases = BTreeMap::new();
    for (&(a, b), &s) in &source.edge_creases {
        if let (Some(&na), Some(&nb)) = (remap.get(&a), remap.get(&b)) {
            let key = canonical_edge(na, nb);
            if existing_edges.contains(&key) {
                edge_creases.insert(key, s);
            }
        }
    }
    let mut vertex_creases = BTreeMap::new();
    for (&v, &s) in &source.vertex_creases {
        if let Some(&nv) = remap.get(&v) {
            vertex_creases.insert(nv, s);
        }
    }
    let cage = SubdCage {
        vertices: new_verts,
        faces,
        edge_creases,
        vertex_creases,
    };
    cage.validate()?;
    Ok(cage)
}

fn count_cage_edges(faces: &[Vec<usize>]) -> BTreeMap<(usize, usize), usize> {
    let mut counts = BTreeMap::new();
    for face in faces {
        let k = face.len();
        for i in 0..k {
            *counts
                .entry(canonical_edge(face[i], face[(i + 1) % k]))
                .or_insert(0) += 1;
        }
    }
    counts
}

fn trace_directed_loop(
    start: usize,
    first_next: usize,
    next_map: &BTreeMap<usize, Vec<usize>>,
    visited: &mut BTreeSet<(usize, usize)>,
) -> Option<Vec<usize>> {
    let mut loop_verts = vec![start];
    let mut curr = first_next;
    visited.insert((start, curr));
    while curr != start {
        if loop_verts.contains(&curr) {
            return None;
        }
        loop_verts.push(curr);
        let next = next_map
            .get(&curr)?
            .iter()
            .copied()
            .find(|&n| !visited.contains(&(curr, n)))?;
        visited.insert((curr, next));
        curr = next;
    }
    (loop_verts.len() >= 3).then_some(loop_verts)
}

fn compute_vertex_normals(cage: &SubdCage) -> Vec<[f64; 3]> {
    let mut accum = vec![[0.0; 3]; cage.vertices.len()];
    for face in &cage.faces {
        let p0 = cage.vertices[face[0]];
        let mut area = [0.0; 3];
        for i in 1..(face.len() - 1) {
            let e1 = vec_sub(cage.vertices[face[i]], p0);
            let e2 = vec_sub(cage.vertices[face[i + 1]], p0);
            area = vec_add(area, vec_cross(e1, e2));
        }
        for &vi in face {
            accum[vi] = vec_add(accum[vi], area);
        }
    }
    accum
        .into_iter()
        .map(|n| vec_normalize(n).unwrap_or([0.0, 0.0, 1.0]))
        .collect()
}

fn face_area_norm(face: &[usize], vertices: &[[f64; 3]]) -> f64 {
    let p0 = vertices[face[0]];
    let mut sum = [0.0; 3];
    for i in 1..(face.len() - 1) {
        let c = vec_cross(
            vec_sub(vertices[face[i]], p0),
            vec_sub(vertices[face[i + 1]], p0),
        );
        sum = vec_add(sum, c);
    }
    vec_norm(sum)
}
