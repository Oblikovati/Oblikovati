// SPDX-License-Identifier: GPL-2.0-only
//! Deterministic surface-to-mesh / surface-to-quad-cage helpers and associative refresh
//! for `SurfacingOperation::MeshSurface` and `SurfacingOperation::SubdSurface` (#4257, #4258, #4261).

mod surface_mesh;

use self::surface_mesh::{mesh_of_patch, mesh_of_sheet};
use super::MeshToolInputs;
use super::eval_mesh_edit::edited_mesh;
use super::freeform_promote::freeform_to_subd_cage;
use super::inputs::{SurfacingGeometryRef, resolve_surface_body_ref_before};
use super::inputs_resolve::feature_prefix_slice;
use super::replacement_chain::follow_surfacing_chain;
use super::resolve::ResolveCtx;
use super::resolve_pieces::surface_and_parts;
use crate::feature::{FeatureId, work_geometry::WorkGeometryDefinition};
use crate::history::DocumentSnapshot;
use crate::surfacing::mesh::{TriangleMesh, joined_meshes};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::subd::spaced_cage;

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

/// Read the sources of a mesh tool again. Only a cut with a history has a reference to a curve, and
/// only a position has a target.
pub(super) fn refresh_mesh(
    (mesh, inputs): (&mut TriangleMesh, &mut MeshToolInputs),
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    if let Some(curve) = ctx.curve_at(0)? {
        inputs.curve = Some(curve);
    }
    let Some(position) = &mut inputs.position else {
        return refresh_mesh_surface(mesh, ctx);
    };
    // The second body is the target, which does not become a part of the mesh.
    let sources = [&mut *mesh, &mut position.target];
    for (made, source) in sources.into_iter().zip(&ctx.refs.body_refs) {
        *made = mesh_of_body(ctx.snapshot, source, ctx.self_id)?;
    }
    Ok(())
}

/// Refresh `SurfacingOperation::MeshSurface` from its referenced upstream body, if any.
fn refresh_mesh_surface(mesh: &mut TriangleMesh, ctx: &ResolveCtx<'_>) -> Result<(), String> {
    let Some(r) = ctx.first_surf_ref() else {
        return Ok(());
    };
    *mesh = mesh_of_body(ctx.snapshot, r, ctx.self_id)?;
    // A merge and a bridge can have more than one source.
    let others = ctx.refs.body_refs.iter().skip(1);
    let others = others.map(|it| mesh_of_body(ctx.snapshot, it, ctx.self_id));
    let others = others.collect::<Result<Vec<_>, _>>()?;
    if !others.is_empty() {
        *mesh = joined_meshes(&[vec![std::mem::take(mesh)], others].concat());
    }
    Ok(())
}

/// The mesh that a mesh feature makes, or a mesh of a surface with its trims at the display
/// tolerance.
///
/// Example: `let mesh = mesh_of_body(&snapshot, &reference, None)?;`
pub(crate) fn mesh_of_body(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Result<TriangleMesh, String> {
    if let Some(upstream_mesh) = find_upstream_mesh(snapshot, r, before) {
        return Ok(upstream_mesh);
    }
    let (patch, trimmed) = surface_and_parts(snapshot, r, before, 0)?;
    match trimmed {
        Some((sheet, _)) => mesh_of_sheet(&sheet),
        None => Ok(mesh_of_patch(&patch)),
    }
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
    let resolve_patch =
        || Ok::<_, String>(resolve_surface_body_ref_before(ctx.snapshot, r, ctx.self_id)?.0);
    let recipe = ctx.curve_edit_recipe;
    (*vertices, *faces) = if let Some(spacing) = recipe.and_then(|it| it.grid_spacing()) {
        spaced_cage(&resolve_patch()?, spacing)?
    } else if let Some(cage) = find_upstream_subd_cage(ctx.snapshot, r, ctx.self_id)? {
        cage
    } else {
        patch_to_quad_cage(&resolve_patch()?)?
    };
    Ok(())
}

fn mesh_from_surfacing(
    snapshot: &DocumentSnapshot,
    fid: FeatureId,
    def: &super::SurfacingFeatureDefinition,
) -> Option<TriangleMesh> {
    let op = def
        .resolve_with_snapshot(snapshot, Some(fid))
        .unwrap_or_else(|_| def.operation().clone());
    mesh_from_op(op, def.mesh_options().is_some())
}

fn mesh_from_op(op: super::SurfacingOperation, has_opts: bool) -> Option<TriangleMesh> {
    let super::SurfacingOperation::MeshSurface {
        kind,
        mesh,
        iterations,
        factor,
        inputs,
    } = op
    else {
        return None;
    };
    if has_opts && kind.is_in_place() {
        return edited_mesh(kind, &mesh, (iterations, factor), &inputs).ok();
    }
    Some(mesh)
}

fn find_upstream_mesh(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Option<TriangleMesh> {
    let (feature, definition) = upstream_surfacing(snapshot, r, before)?;
    mesh_from_surfacing(snapshot, feature, definition)
}

/// The triangles of a body that a mesh feature made; `None` for a surface, also when a mesh was
/// its source.
///
/// Example: `let mesh = faceted_mesh(&snapshot, &reference, None);`
pub(crate) fn faceted_mesh(
    snapshot: &DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Option<TriangleMesh> {
    let (feature, definition) = upstream_surfacing(snapshot, r, before)?;
    definition.mesh_options()?;
    let super::SurfacingOperation::MeshSurface { kind, .. } = definition.operation() else {
        return None;
    };
    let has_facets = kind.is_in_place() || *kind == super::SurfacingMeshKind::NurbsToMesh;
    has_facets
        .then(|| mesh_from_surfacing(snapshot, feature, definition))
        .flatten()
}

fn upstream_surfacing<'a>(
    snapshot: &'a DocumentSnapshot,
    r: &SurfacingGeometryRef,
    before: Option<FeatureId>,
) -> Option<(FeatureId, &'a super::SurfacingFeatureDefinition)> {
    let root = locate_upstream_feature(snapshot, r, before)?.id();
    let features = feature_prefix_slice(snapshot, before);
    let start = features.iter().position(|feature| feature.id() == root)?;
    let end = follow_surfacing_chain(snapshot, features, start, r)?;
    Some((end.record.id(), end.definition))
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
    let prefix = feature_prefix_slice(snapshot, before);
    match feature_id {
        Some(fid) => prefix.iter().find(|f| f.id() == *fid),
        None => prefix.iter().find(|f| f.name() == feature),
    }
}
