// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation helpers for `MeshSurface` operations: faceted STL B-Rep body construction
//! and Mesh-to-NURBS surface fitting honoring `MeshFeatureOptions` (#4258, #4261).

use super::eval_primitives::body_only_err;
use super::{MeshFeatureOptions, SurfacingMeshKind};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepCurveModel, BrepEdgeModel, BrepEdgeUseModel, BrepFaceModel, BrepLoopModel,
    BrepLumpModel, BrepShellModel, BrepSurfaceModel, BrepVertexModel,
};
use crate::surfacing::mesh::{
    TriangleMesh, canonical_edge, decimate_mesh_shortest_edge,
    fill_planar_boundary_holes_with_max_size, fit_nurbs_patch_to_points, mesh_offset,
    taubin_smooth_mesh, weld_duplicate_vertices,
};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, vec_cross, vec_dist, vec_dot, vec_norm, vec_normalize,
    vec_sub,
};
use std::collections::BTreeMap;

const MAX_FIT_NURBS_DEGREE: usize = 5;
type OrientedTriangle = ([usize; 3], [f64; 3]);

/// Return `true` when `NurbsToMesh` runs in legacy GUI tessellation mode (`mesh_options` absent
/// and positive `factor` carrying `max_edge_length`).
pub(super) fn is_legacy_gui_nurbs_to_mesh(
    mesh_options: Option<MeshFeatureOptions>,
    factor: f64,
) -> bool {
    mesh_options.is_none() && factor.is_finite() && factor > 0.0
}

/// Build a real faceted planar `BrepBodyModel` directly from all non-degenerate triangles of
/// `mesh`, honoring `solid` with strict watertight closed-manifold validation (#4258).
pub(super) fn eval_faceted_mesh_body(
    mesh: &TriangleMesh,
    solid: bool,
) -> Result<BrepBodyModel, String> {
    mesh.validate().map_err(|e| e.to_string())?;
    let welded = weld_duplicate_vertices(mesh, crate::tolerances::GEOMETRIC_COINCIDENCE_TOL)
        .map_err(|e| e.to_string())?;
    let valid_tris = collect_valid_triangles(&welded)?;
    if solid {
        validate_closed_solid_mesh(&welded.vertices, &valid_tris)?;
    }
    Ok(build_faceted_brep_body(
        &welded.vertices,
        &valid_tris,
        solid,
    ))
}

fn collect_valid_triangles(mesh: &TriangleMesh) -> Result<Vec<OrientedTriangle>, String> {
    let valid: Vec<OrientedTriangle> = mesh
        .triangles
        .iter()
        .filter_map(|&tri| valid_triangle_normal(&mesh.vertices, tri).map(|n| (tri, n)))
        .collect();
    if valid.is_empty() {
        return Err("faceted mesh requires at least one non-degenerate triangle".into());
    }
    Ok(valid)
}

fn valid_triangle_normal(verts: &[[f64; 3]], [a, b, c]: [usize; 3]) -> Option<[f64; 3]> {
    if a == b || b == c || c == a {
        return None;
    }
    let (pa, pb, pc) = (verts[a], verts[b], verts[c]);
    let tol = crate::tolerances::CONFUSION_TOL;
    if vec_dist(pa, pb) <= tol || vec_dist(pb, pc) <= tol || vec_dist(pc, pa) <= tol {
        return None;
    }
    let cross = vec_cross(vec_sub(pb, pa), vec_sub(pc, pa));
    if vec_norm(cross) <= 2.0 * tol * tol {
        return None;
    }
    vec_normalize(cross)
}

fn validate_closed_solid_mesh(verts: &[[f64; 3]], tris: &[OrientedTriangle]) -> Result<(), String> {
    if tris.len() < 4 {
        return Err(format!(
            "solid mesh requires a closed polyhedron (>= 4 triangles), got {}",
            tris.len()
        ));
    }
    check_watertight_edges(tris)?;
    check_non_coplanar_volume(verts, tris)
}

fn check_watertight_edges(tris: &[OrientedTriangle]) -> Result<(), String> {
    let mut counts: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for &([a, b, c], _) in tris {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            *counts.entry(canonical_edge(u, v)).or_insert(0) += 1;
        }
    }
    let open = counts.values().filter(|&&c| c == 1).count();
    let non_manifold = counts.values().filter(|&&c| c > 2).count();
    if open > 0 || non_manifold > 0 {
        return Err(format!(
            "solid mesh must be closed and watertight: found {open} open boundary edge(s) and {non_manifold} non-manifold edge(s)"
        ));
    }
    Ok(())
}

fn check_non_coplanar_volume(verts: &[[f64; 3]], tris: &[OrientedTriangle]) -> Result<(), String> {
    let ([a0, _, _], n0) = tris[0];
    let p0 = verts[a0];
    let max_off_plane = tris
        .iter()
        .flat_map(|([a, b, c], _)| [*a, *b, *c])
        .map(|vi| vec_dot(vec_sub(verts[vi], p0), n0).abs())
        .fold(0.0_f64, f64::max);
    let tol = crate::tolerances::CONFUSION_TOL;
    if !max_off_plane.is_finite() || max_off_plane <= tol {
        return Err(format!(
            "solid mesh must enclose positive 3D volume (max out-of-plane extent {max_off_plane} <= {tol})"
        ));
    }
    Ok(())
}

fn build_faceted_brep_body(
    verts: &[[f64; 3]],
    tris: &[OrientedTriangle],
    solid: bool,
) -> BrepBodyModel {
    let vertices = build_brep_vertices(verts);
    let (edges, faces) = build_mesh_edges_and_faces(verts, tris);
    let face_ids = (0..faces.len() as i32).collect();
    BrepBodyModel {
        solid,
        vertices,
        edges,
        faces,
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel { faces: face_ids }],
            wires: Vec::new(),
        }],
    }
}

fn build_brep_vertices(verts: &[[f64; 3]]) -> Vec<BrepVertexModel> {
    verts
        .iter()
        .map(|p| BrepVertexModel {
            position: vec![p[0], p[1], p[2]],
            associative_id: 0,
        })
        .collect()
}

fn build_mesh_edges_and_faces(
    verts: &[[f64; 3]],
    tris: &[OrientedTriangle],
) -> (Vec<BrepEdgeModel>, Vec<BrepFaceModel>) {
    let mut edge_index: BTreeMap<(usize, usize), i32> = BTreeMap::new();
    let mut edges = Vec::new();
    let mut faces = Vec::with_capacity(tris.len());
    for &(tri, normal) in tris {
        faces.push(build_triangle_face(
            verts,
            tri,
            normal,
            &mut edge_index,
            &mut edges,
        ));
    }
    (edges, faces)
}

fn build_triangle_face(
    verts: &[[f64; 3]],
    [a, b, c]: [usize; 3],
    normal: [f64; 3],
    edge_index: &mut BTreeMap<(usize, usize), i32>,
    edges: &mut Vec<BrepEdgeModel>,
) -> BrepFaceModel {
    let uses = [(a, b), (b, c), (c, a)]
        .into_iter()
        .map(|(u, v)| edge_use_for(verts, u, v, edge_index, edges))
        .collect();
    BrepFaceModel {
        surface: plane_surface_model(verts[a], normal),
        loops: vec![BrepLoopModel { uses }],
        ..Default::default()
    }
}

fn plane_surface_model(origin: [f64; 3], normal: [f64; 3]) -> BrepSurfaceModel {
    BrepSurfaceModel {
        kind: "plane".to_string(),
        origin: Some(vec![origin[0], origin[1], origin[2]]),
        normal: Some(vec![normal[0], normal[1], normal[2]]),
        ..Default::default()
    }
}

fn edge_use_for(
    verts: &[[f64; 3]],
    u: usize,
    v: usize,
    edge_index: &mut BTreeMap<(usize, usize), i32>,
    edges: &mut Vec<BrepEdgeModel>,
) -> BrepEdgeUseModel {
    let key = canonical_edge(u, v);
    let edge = *edge_index.entry(key).or_insert_with(|| {
        let id = edges.len() as i32;
        edges.push(make_line_edge_model(verts[key.0], verts[key.1], key));
        id
    });
    BrepEdgeUseModel {
        edge,
        opposed: u > v,
        pcurve: None,
    }
}

fn make_line_edge_model(p0: [f64; 3], p1: [f64; 3], key: (usize, usize)) -> BrepEdgeModel {
    BrepEdgeModel {
        curve: BrepCurveModel {
            kind: "lineSegment".to_string(),
            points: Some(vec![p0[0], p0[1], p0[2], p1[0], p1[1], p1[2]]),
            ..Default::default()
        },
        start_vertex: key.0 as i32,
        end_vertex: key.1 as i32,
        associative_id: 0,
    }
}

/// Evaluate a `MeshSurface` operation via `surfacing::mesh::*` into a `NurbsSurfacePatch`.
pub(super) fn eval_mesh_surface(
    kind: SurfacingMeshKind,
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
    mesh_options: Option<MeshFeatureOptions>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    validate_mesh_surface(mesh, factor)?;
    match kind {
        SurfacingMeshKind::NurbsToMesh => eval_nurbs_to_mesh_patch(mesh, factor, mesh_options),
        SurfacingMeshKind::FitNurbsFromMesh => {
            eval_mesh_fit_nurbs(mesh, iterations, factor, mesh_options)
        }
        other => eval_mesh_edit_kind(other, mesh, iterations, factor),
    }
}

fn eval_nurbs_to_mesh_patch(
    mesh: &TriangleMesh,
    factor: f64,
    mesh_options: Option<MeshFeatureOptions>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    if is_legacy_gui_nurbs_to_mesh(mesh_options, factor) {
        return fit_mesh_patch(mesh, 2, 2, None);
    }
    body_only_err("MeshSurface(NurbsToMesh) produces a faceted B-Rep body")
}

fn eval_mesh_edit_kind(
    kind: SurfacingMeshKind,
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    match kind {
        SurfacingMeshKind::MeshSmooth => eval_mesh_smooth(mesh, iterations, factor),
        SurfacingMeshKind::MeshReduce => eval_mesh_reduce(mesh, iterations),
        SurfacingMeshKind::MeshHoleFill => eval_mesh_hole_fill(mesh, iterations, factor),
        SurfacingMeshKind::MeshOffset => eval_mesh_offset(mesh, factor),
        SurfacingMeshKind::NurbsToMesh | SurfacingMeshKind::FitNurbsFromMesh => {
            body_only_err("unexpected non-edit mesh kind")
        }
    }
}

fn validate_mesh_surface(mesh: &TriangleMesh, factor: f64) -> Result<(), PrimarySurfaceError> {
    mesh.validate()
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    if !factor.is_finite() {
        return Err(PrimarySurfaceError::InvalidInput(
            "meshSurface factor must be finite".into(),
        ));
    }
    Ok(())
}

fn eval_mesh_smooth(
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let iters = (iterations as usize).max(1);
    let lambda = if factor > 0.0 && factor < 1.0 {
        factor
    } else {
        0.5
    };
    let smoothed = taubin_smooth_mesh(mesh, lambda, -(lambda + 0.03), iters, true)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    fit_mesh_patch(&smoothed, 3, 3, None)
}

fn eval_mesh_reduce(
    mesh: &TriangleMesh,
    iterations: u32,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let target = (iterations as usize).max(4);
    let reduced = decimate_mesh_shortest_edge(mesh, target)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    fit_mesh_patch(&reduced, 2, 2, None)
}

fn eval_mesh_hole_fill(
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let max_edges = if iterations == 0 {
        usize::MAX
    } else {
        iterations as usize
    };
    let filled = fill_planar_boundary_holes_with_max_size(mesh, max_edges)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    let final_mesh = match factor.round() as i32 {
        1 => taubin_smooth_mesh(&filled.mesh, 0.35, -0.38, 2, true),
        2 => taubin_smooth_mesh(&filled.mesh, 0.5, -0.53, 5, true),
        _ => Ok(filled.mesh),
    }
    .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    fit_mesh_patch(&final_mesh, 3, 3, None)
}

fn eval_mesh_offset(
    mesh: &TriangleMesh,
    factor: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let offset =
        mesh_offset(mesh, factor).map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))?;
    fit_mesh_patch(&offset, 3, 3, None)
}

fn eval_mesh_fit_nurbs(
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
    mesh_options: Option<MeshFeatureOptions>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let u_deg = resolve_fit_degree_u(iterations)?;
    let v_deg = resolve_fit_degree_v(factor)?;
    let target_spans = mesh_options.and_then(|opts| opts.target_spans);
    fit_mesh_patch(mesh, u_deg, v_deg, target_spans)
}

fn resolve_fit_degree_u(iterations: u32) -> Result<usize, PrimarySurfaceError> {
    let deg = iterations as usize;
    if deg == 0 {
        return Ok(3);
    }
    if deg <= MAX_FIT_NURBS_DEGREE {
        return Ok(deg);
    }
    Err(PrimarySurfaceError::InvalidInput(format!(
        "fitNurbsFromMesh u_degree ({deg}): expected 0 (default 3) or 1..={MAX_FIT_NURBS_DEGREE}"
    )))
}

fn resolve_fit_degree_v(factor: f64) -> Result<usize, PrimarySurfaceError> {
    if factor == 0.0 {
        return Ok(3);
    }
    crate::tolerances::checked_bounded_int(factor, 1, MAX_FIT_NURBS_DEGREE as i64)
        .map(|deg| deg as usize)
        .map_err(|detail| {
            PrimarySurfaceError::InvalidInput(format!(
                "fitNurbsFromMesh v_degree ({factor}): expected 0 (default 3) or {detail}"
            ))
        })
}

fn resolve_fit_ctrl_counts(
    u_deg: usize,
    v_deg: usize,
    target_spans: Option<[usize; 2]>,
) -> Result<(usize, usize), PrimarySurfaceError> {
    let Some([nu, nv]) = target_spans else {
        return Ok(((u_deg + 1).max(3), (v_deg + 1).max(3)));
    };
    if nu < u_deg + 1 || nv < v_deg + 1 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "fitNurbsFromMesh target_spans ({nu}x{nv}): expected nu >= {} and nv >= {}",
            u_deg + 1,
            v_deg + 1
        )));
    }
    Ok((nu, nv))
}

fn fit_mesh_patch(
    mesh: &TriangleMesh,
    u_deg: usize,
    v_deg: usize,
    target_spans: Option<[usize; 2]>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let (u_ctrl, v_ctrl) = resolve_fit_ctrl_counts(u_deg, v_deg, target_spans)?;
    fit_nurbs_patch_to_points(&mesh.vertices, u_deg, v_deg, u_ctrl, v_ctrl)
        .map(|r| r.patch)
        .map_err(|e| PrimarySurfaceError::InvalidInput(e.to_string()))
}
