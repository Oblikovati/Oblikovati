// SPDX-License-Identifier: GPL-2.0-only
//! Extended triangle mesh operations: plane cut, boundary loop extraction, vertex-normal offset,
//! orientation reversal, boundary stitching, and boundary collar extrusion
//! (Milestone M49 Step 6B-3, #4258).

use super::{
    MeshError, canonical_edge,
    io::TriangleMesh,
    repair::{remove_degenerate_triangles, weld_duplicate_vertices},
    repair_helpers::{count_undirected_edges, trace_boundary_loop},
};
use crate::surfacing::primary_surfaces::{vec_add, vec_dot, vec_normalize, vec_scale, vec_sub};
use std::collections::{BTreeMap, BTreeSet};

/// Split `mesh` along the plane `(plane_origin, plane_normal)` into `(positive_mesh, negative_mesh)`.
///
/// Triangles straddling the plane are split cleanly along the intersection line while preserving
/// original triangle winding on both sides.
///
/// Example: `let (pos, neg) = mesh_cut_with_plane(&mesh, [0.0; 3], [0.0, 0.0, 1.0])?;`
pub fn mesh_cut_with_plane(
    mesh: &TriangleMesh,
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
) -> Result<(TriangleMesh, TriangleMesh), MeshError> {
    mesh.validate()?;
    if plane_origin.iter().any(|c| !c.is_finite()) {
        return Err(MeshError::InvalidParameter(
            "plane_origin must be finite".into(),
        ));
    }
    let normal = vec_normalize(plane_normal).ok_or_else(|| {
        MeshError::InvalidParameter("plane_normal must be finite and non-zero".into())
    })?;

    let mut pos_verts: Vec<[f64; 3]> = Vec::new();
    let mut pos_tris: Vec<[usize; 3]> = Vec::new();
    let mut neg_verts: Vec<[f64; 3]> = Vec::new();
    let mut neg_tris: Vec<[usize; 3]> = Vec::new();
    let eps = crate::tolerances::SINGULARITY_TOL;

    for &[ia, ib, ic] in &mesh.triangles {
        let pts = [mesh.vertices[ia], mesh.vertices[ib], mesh.vertices[ic]];
        let d = [
            vec_dot(vec_sub(pts[0], plane_origin), normal),
            vec_dot(vec_sub(pts[1], plane_origin), normal),
            vec_dot(vec_sub(pts[2], plane_origin), normal),
        ];

        let all_non_neg = d.iter().all(|&v| v >= -eps);
        let all_non_pos = d.iter().all(|&v| v <= eps);
        if all_non_neg && !all_non_pos {
            push_tri(&mut pos_verts, &mut pos_tris, pts);
            continue;
        }
        if all_non_pos && !all_non_neg {
            push_tri(&mut neg_verts, &mut neg_tris, pts);
            continue;
        }
        if all_non_neg && all_non_pos {
            // Coplanar triangle: place on positive side deterministically.
            push_tri(&mut pos_verts, &mut pos_tris, pts);
            continue;
        }

        // Straddling triangle: check if one vertex lies on the plane and the other two straddle.
        if let Some(on_idx) = (0..3).find(|&k| d[k].abs() <= eps) {
            let i1 = (on_idx + 1) % 3;
            let i2 = (on_idx + 2) % 3;
            let m = lerp_plane_hit(pts[i1], pts[i2], d[i1], d[i2]);
            let t1 = [pts[on_idx], pts[i1], m];
            let t2 = [pts[on_idx], m, pts[i2]];
            if d[i1] > 0.0 {
                push_tri(&mut pos_verts, &mut pos_tris, t1);
                push_tri(&mut neg_verts, &mut neg_tris, t2);
            } else {
                push_tri(&mut neg_verts, &mut neg_tris, t1);
                push_tri(&mut pos_verts, &mut pos_tris, t2);
            }
            continue;
        }

        // Strict 1-vs-2 split: find the solo vertex whose sign differs from the other two.
        let solo = (0..3)
            .find(|&k| {
                let s0 = d[k] > 0.0;
                let s1 = d[(k + 1) % 3] > 0.0;
                let s2 = d[(k + 2) % 3] > 0.0;
                s0 != s1 && s0 != s2
            })
            .unwrap_or(0);
        let i1 = (solo + 1) % 3;
        let i2 = (solo + 2) % 3;
        let m01 = lerp_plane_hit(pts[solo], pts[i1], d[solo], d[i1]);
        let m02 = lerp_plane_hit(pts[solo], pts[i2], d[solo], d[i2]);
        let solo_tri = [pts[solo], m01, m02];
        let quad_a = [m01, pts[i1], pts[i2]];
        let quad_b = [m01, pts[i2], m02];
        if d[solo] > 0.0 {
            push_tri(&mut pos_verts, &mut pos_tris, solo_tri);
            push_tri(&mut neg_verts, &mut neg_tris, quad_a);
            push_tri(&mut neg_verts, &mut neg_tris, quad_b);
        } else {
            push_tri(&mut neg_verts, &mut neg_tris, solo_tri);
            push_tri(&mut pos_verts, &mut pos_tris, quad_a);
            push_tri(&mut pos_verts, &mut pos_tris, quad_b);
        }
    }

    let pos_raw = TriangleMesh::new(pos_verts, pos_tris)?;
    let neg_raw = TriangleMesh::new(neg_verts, neg_tris)?;
    let pos = remove_degenerate_triangles(
        &weld_duplicate_vertices(&pos_raw, crate::tolerances::DIRECTION_TOL)?,
        crate::tolerances::ULTRA_FINE_TOL,
    )?;
    let neg = remove_degenerate_triangles(
        &weld_duplicate_vertices(&neg_raw, crate::tolerances::DIRECTION_TOL)?,
        crate::tolerances::ULTRA_FINE_TOL,
    )?;
    Ok((pos, neg))
}

/// Extract ordered open boundary vertex loops from `mesh`.
///
/// Each returned loop is a cyclic sequence of vertex indices ordered along the mesh's boundary
/// half-edges.
///
/// Example: `let loops = mesh_extract_boundaries(&open_mesh)?;`
pub fn mesh_extract_boundaries(mesh: &TriangleMesh) -> Result<Vec<Vec<usize>>, MeshError> {
    mesh.validate()?;
    let edge_counts = count_undirected_edges(&mesh.triangles);
    let mut next_map: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for &[a, b, c] in &mesh.triangles {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            if edge_counts.get(&canonical_edge(u, v)) == Some(&1) {
                next_map.entry(u).or_default().push(v);
            }
        }
    }

    let mut visited: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut loops = Vec::new();
    let mut starts: Vec<usize> = next_map.keys().copied().collect();
    starts.sort_unstable();
    for start in starts {
        let Some(targets) = next_map.get(&start) else {
            continue;
        };
        for &first_next in targets {
            if visited.contains(&(start, first_next)) {
                continue;
            }
            if let Some(loop_verts) =
                trace_boundary_loop(start, first_next, &next_map, &mut visited)
            {
                loops.push(loop_verts);
            }
        }
    }
    Ok(loops)
}

/// Offset every vertex of `mesh` along its area-weighted unit vertex normal by `distance`.
///
/// Example: `let shifted = mesh_offset(&mesh, 0.5)?;`
pub fn mesh_offset(mesh: &TriangleMesh, distance: f64) -> Result<TriangleMesh, MeshError> {
    mesh.validate()?;
    if !distance.is_finite() {
        return Err(MeshError::InvalidParameter(format!(
            "offset distance must be finite, got {distance}"
        )));
    }
    let normals = mesh.vertex_normals();
    let vertices = mesh
        .vertices
        .iter()
        .zip(normals.iter())
        .map(|(&p, &n)| vec_add(p, vec_scale(n, distance)))
        .collect();
    TriangleMesh::new(vertices, mesh.triangles.clone())
}

/// Reverse the winding order of every triangle in `mesh` (`[a, b, c]` -> `[a, c, b]`).
///
/// Example: `let flipped = mesh_reverse_orientation(&mesh)?;`
pub fn mesh_reverse_orientation(mesh: &TriangleMesh) -> Result<TriangleMesh, MeshError> {
    mesh.validate()?;
    let triangles = mesh.triangles.iter().map(|&[a, b, c]| [a, c, b]).collect();
    TriangleMesh::new(mesh.vertices.clone(), triangles)
}

/// Merge `mesh_a` and `mesh_b` and weld coincident vertices within `weld_tol`.
///
/// Example: `let stitched = mesh_stitch(&left_half, &right_half, 1e-6)?;`
pub fn mesh_stitch(
    mesh_a: &TriangleMesh,
    mesh_b: &TriangleMesh,
    weld_tol: f64,
) -> Result<TriangleMesh, MeshError> {
    mesh_a.validate()?;
    mesh_b.validate()?;
    if !weld_tol.is_finite() || weld_tol < 0.0 {
        return Err(MeshError::InvalidParameter(format!(
            "weld_tol must be finite and >= 0, got {weld_tol}"
        )));
    }
    let offset = mesh_a.vertices.len();
    let mut vertices = Vec::with_capacity(offset + mesh_b.vertices.len());
    vertices.extend_from_slice(&mesh_a.vertices);
    vertices.extend_from_slice(&mesh_b.vertices);

    let mut triangles = Vec::with_capacity(mesh_a.triangles.len() + mesh_b.triangles.len());
    triangles.extend_from_slice(&mesh_a.triangles);
    for &[a, b, c] in &mesh_b.triangles {
        triangles.push([a + offset, b + offset, c + offset]);
    }
    let merged = TriangleMesh::new(vertices, triangles)?;
    weld_duplicate_vertices(&merged, weld_tol)
}

/// Extrude a clean quad-triangulated collar strip from open boundary `loop_vertices` along
/// `direction` by `length`, preserving manifold orientation with `mesh`.
///
/// Example: `let extended = mesh_collar(&open_mesh, &loops[0], [0.0, 0.0, 1.0], 2.0)?;`
pub fn mesh_collar(
    mesh: &TriangleMesh,
    loop_vertices: &[usize],
    direction: [f64; 3],
    length: f64,
) -> Result<TriangleMesh, MeshError> {
    mesh.validate()?;
    if loop_vertices.len() < 3 {
        return Err(MeshError::InvalidParameter(format!(
            "collar loop must have at least 3 vertices, got {}",
            loop_vertices.len()
        )));
    }
    if !length.is_finite() || length.abs() <= crate::tolerances::SINGULARITY_TOL {
        return Err(MeshError::InvalidParameter(format!(
            "collar length must be finite and non-zero, got {length}"
        )));
    }
    let unit_dir = vec_normalize(direction).ok_or_else(|| {
        MeshError::InvalidParameter("collar direction must be finite and non-zero".into())
    })?;
    let v_count = mesh.vertices.len();
    for &vi in loop_vertices {
        if vi >= v_count {
            return Err(MeshError::InvalidParameter(format!(
                "collar loop vertex index {vi} out of range (vertex count {v_count})"
            )));
        }
    }

    let mut directed_edges: BTreeSet<(usize, usize)> = BTreeSet::new();
    for &[a, b, c] in &mesh.triangles {
        directed_edges.insert((a, b));
        directed_edges.insert((b, c));
        directed_edges.insert((c, a));
    }

    let offset = vec_scale(unit_dir, length);
    let mut vertices = mesh.vertices.clone();
    let k = loop_vertices.len();
    let base = vertices.len();
    for &vi in loop_vertices {
        vertices.push(vec_add(mesh.vertices[vi], offset));
    }

    let mut triangles = mesh.triangles.clone();
    for i in 0..k {
        let j = (i + 1) % k;
        let u = loop_vertices[i];
        let v = loop_vertices[j];
        let u2 = base + i;
        let v2 = base + j;
        if directed_edges.contains(&(u, v)) {
            // Existing mesh uses (u -> v), so collar uses (v -> u) for manifold winding.
            triangles.push([v, u, u2]);
            triangles.push([v, u2, v2]);
        } else {
            triangles.push([u, v, v2]);
            triangles.push([u, v2, u2]);
        }
    }
    TriangleMesh::new(vertices, triangles)
}

fn push_tri(verts: &mut Vec<[f64; 3]>, tris: &mut Vec<[usize; 3]>, pts: [[f64; 3]; 3]) {
    let base = verts.len();
    verts.extend_from_slice(&pts);
    tris.push([base, base + 1, base + 2]);
}

fn lerp_plane_hit(a: [f64; 3], b: [f64; 3], da: f64, db: f64) -> [f64; 3] {
    let t = (da / (da - db)).clamp(0.0, 1.0);
    vec_add(a, vec_scale(vec_sub(b, a), t))
}
