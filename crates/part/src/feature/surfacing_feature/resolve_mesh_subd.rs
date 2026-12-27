// SPDX-License-Identifier: GPL-2.0-only
//! Deterministic surface-to-mesh / surface-to-quad-cage helpers and associative refresh
//! for `SurfacingOperation::MeshSurface` and `SurfacingOperation::SubdSurface` (#4257, #4258, #4261).

use super::eval::is_in_place_mesh;
use super::eval_mesh_edit::edited_mesh;
use super::freeform_grid::grid_cage;
use super::freeform_promote::freeform_to_subd_cage;
use super::inputs::{SurfacingGeometryRef, resolve_surface_body_ref_before};
use super::inputs_resolve::{feature_prefix_slice, follow_surfacing_chain};
use super::kinds::CurveEditRecipe;
use super::resolve::ResolveCtx;
use crate::feature::{FeatureId, work_geometry::WorkGeometryDefinition};
use crate::history::DocumentSnapshot;
use crate::surfacing::mesh::TriangleMesh;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;

/// Deterministically sample a [`NurbsSurfacePatch`] into an `nu x nv` [`TriangleMesh`].
pub(crate) fn patch_to_triangle_mesh(
    patch: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
) -> TriangleMesh {
    let (nu, nv) = (nu.max(2), nv.max(2));
    let vertices = sample_patch_grid(patch, nu, nv);
    let triangles = build_grid_triangles(nu, nv);
    TriangleMesh {
        vertices,
        triangles,
    }
}

pub(super) fn sample_patch_grid(patch: &NurbsSurfacePatch, nu: usize, nv: usize) -> Vec<[f64; 3]> {
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    let mut vertices = Vec::with_capacity(nu * nv);
    for iu in 0..nu {
        let u = u0 + (u1 - u0) * (iu as f64 / (nu - 1) as f64);
        for iv in 0..nv {
            let v = v0 + (v1 - v0) * (iv as f64 / (nv - 1) as f64);
            vertices.push(patch.eval(u, v));
        }
    }
    vertices
}

fn build_grid_triangles(nu: usize, nv: usize) -> Vec<[usize; 3]> {
    let mut triangles = Vec::with_capacity((nu - 1) * (nv - 1) * 2);
    for iu in 0..(nu - 1) {
        for iv in 0..(nv - 1) {
            let a = iu * nv + iv;
            triangles.push([a, a + nv, a + nv + 1]);
            triangles.push([a, a + nv + 1, a + 1]);
        }
    }
    triangles
}

pub(crate) type CageTuple = (Vec<[f64; 3]>, Vec<Vec<usize>>);

/// Build a quad SubD control cage from a [`NurbsSurfacePatch`]'s CV grid (minimum 2x2 grid).
pub(crate) fn patch_to_quad_cage(patch: &NurbsSurfacePatch) -> Result<CageTuple, String> {
    let nu = patch.cv_grid.len();
    let nv = patch.cv_grid.first().map_or(0, Vec::len);
    if nu < 2 || nv < 2 {
        return Err("target surface CV grid must be at least 2x2 for SubD cage".into());
    }
    let vertices: Vec<[f64; 3]> = patch.cv_grid.iter().flatten().copied().collect();
    let faces = build_grid_quads(nu, nv);
    Ok((vertices, faces))
}

pub(super) fn build_grid_quads(nu: usize, nv: usize) -> Vec<Vec<usize>> {
    let mut faces = Vec::with_capacity((nu - 1) * (nv - 1));
    for iu in 0..(nu - 1) {
        for iv in 0..(nv - 1) {
            let a = iu * nv + iv;
            faces.push(vec![a, a + nv, a + nv + 1, a + 1]);
        }
    }
    faces
}

/// Refresh `SurfacingOperation::MeshSurface` from its referenced upstream body, if any.
pub(super) fn refresh_mesh_surface(
    mesh: &mut TriangleMesh,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let Some(r) = ctx.first_surf_ref() else {
        return Ok(());
    };
    *mesh = mesh_of_body(ctx.snapshot, r, ctx.self_id)?;
    Ok(())
}

/// The mesh that a mesh feature makes, or a mesh with 8 x 8 points of a NURBS surface.
pub(crate) fn mesh_of_body(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Result<TriangleMesh, String> {
    if let Some(upstream_mesh) = find_upstream_mesh(snapshot, r, before) {
        return Ok(upstream_mesh);
    }
    let (patch, _) = resolve_surface_body_ref_before(snapshot, r, before)?;
    Ok(patch_to_triangle_mesh(&patch, 8, 8))
}

/// Refresh `SurfacingOperation::SubdSurface` from its referenced upstream Freeform/SubD/surface body.
pub(super) fn refresh_subd_surface(
    vertices: &mut Vec<[f64; 3]>,
    faces: &mut Vec<Vec<usize>>,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let Some(r) = ctx.first_surf_ref() else {
        return Ok(());
    };
    if let Some(CurveEditRecipe::FreeformGrid { faces: grid }) = ctx.curve_edit_recipe {
        let (patch, _) = resolve_surface_body_ref_before(ctx.snapshot, r, ctx.self_id)?;
        (*vertices, *faces) = grid_cage(&patch, *grid)?;
        return Ok(());
    }
    if let Some((v, f)) = find_upstream_subd_cage(ctx.snapshot, r, ctx.self_id)? {
        *vertices = v;
        *faces = f;
        return Ok(());
    }
    let (patch, _) = resolve_surface_body_ref_before(ctx.snapshot, r, ctx.self_id)?;
    let (v, f) = patch_to_quad_cage(&patch)?;
    *vertices = v;
    *faces = f;
    Ok(())
}

fn find_upstream_mesh(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Option<TriangleMesh> {
    let root = locate_upstream_feature(snapshot, r, before)?.id();
    let features = feature_prefix_slice(snapshot, before);
    let start = features.iter().position(|feature| feature.id() == root)?;
    // A mesh edit keeps the body of its source, thus the last edit has the mesh of that body.
    let (rec, def) = follow_surfacing_chain(features, start)?;
    let op = def
        .resolve_with_snapshot(snapshot, Some(rec.id()))
        .unwrap_or_else(|_| def.operation().clone());
    let super::SurfacingOperation::MeshSurface {
        kind,
        mesh,
        iterations,
        factor,
    } = op
    else {
        return None;
    };
    match def.mesh_options().is_some() && is_in_place_mesh(kind) {
        true => edited_mesh(kind, &mesh, iterations, factor).ok(),
        false => Some(mesh),
    }
}

fn find_upstream_subd_cage(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Result<Option<CageTuple>, String> {
    let Some(rec) = locate_upstream_feature(snapshot, r, before) else {
        return Ok(None);
    };
    match rec.definition() {
        WorkGeometryDefinition::Freeform(def) => {
            let cage = freeform_to_subd_cage(snapshot, def)?;
            Ok(Some((cage.vertices, cage.faces)))
        }
        WorkGeometryDefinition::Surfacing(def) => Ok(extract_subd_op_cage(snapshot, rec.id(), def)),
        _ => Ok(None),
    }
}

fn extract_subd_op_cage(
    snapshot: &DocumentSnapshot,
    fid: FeatureId,
    def: &super::SurfacingFeatureDefinition,
) -> Option<CageTuple> {
    let op = def
        .resolve_with_snapshot(snapshot, Some(fid))
        .unwrap_or_else(|_| def.operation().clone());
    match op {
        super::SurfacingOperation::SubdSurface {
            vertices, faces, ..
        } => Some((vertices, faces)),
        _ => None,
    }
}

fn locate_upstream_feature<'a>(
    snapshot: &'a DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Option<&'a crate::feature::AuthoredFeature<WorkGeometryDefinition>> {
    let SurfacingGeometryRef::SurfaceBody {
        feature,
        feature_id,
        ..
    } = r
    else {
        return None;
    };
    let features = snapshot.work_geometry.features();
    let end = before
        .and_then(|stop| features.iter().position(|f| f.id() == stop))
        .unwrap_or(features.len());
    match feature_id {
        Some(fid) => features[..end].iter().find(|f| f.id() == *fid),
        None => features[..end].iter().find(|f| f.name() == feature),
    }
}
