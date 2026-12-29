// SPDX-License-Identifier: GPL-2.0-only
//! Sketch projection, silhouette, spline handle, and reference key wire handlers.

use super::{
    SketchWireContext, alloc_entity, current_plane, decode_args, encode_reply, projection_curves,
    resolve_sketch_id, silhouette,
};
use crate::{
    document_sketch::{
        DocumentSketchId, DocumentSketchReferenceIndex, DocumentSketches, SketchGeometryProjection,
        SketchProjectionSource, SketchReferenceTarget,
    },
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchPoint2D,
        SketchSplineHandle2D, SketchSplineHandleMode,
    },
};
use oblikovati_api::{Error, wire::*};

pub(super) fn dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH_PROJECT => project_geometry(ctx, request),
        METHOD_SKETCH_PROJECT_SILHOUETTE => silhouette::project_silhouette(ctx, request),
        METHOD_SKETCH_SET_SPLINE_HANDLE => set_spline_handle(ctx, request),
        METHOD_SKETCH_REFERENCE_KEY => reference_key(ctx, request),
        METHOD_SKETCH_RESOLVE_REFERENCE => resolve_reference(ctx, request),
        _ => Err(Error(format!(
            "method {method:?}: expected supported sketch wire method"
        ))),
    }
}

/// Allocate one point per `[x, y]` in `pts`, in order; shared by every handler that builds a
/// curve from explicit points (lines, arcs, DXF import). The curve owns its points, thus the user
/// sees no separate points and a deleted curve takes them with it.
pub(super) fn add_curve_points(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    pts: &[[f64; 2]],
) -> Result<Vec<SketchEntityId>, Error> {
    let mut ids = Vec::with_capacity(pts.len());
    for &pos in pts {
        let id = alloc_entity(ctx.allocator)?;
        geom.add_defining_point(id, pos)
            .map_err(|e| Error(format!("point {pos:?}: {e}")))?;
        ids.push(id);
    }
    Ok(ids)
}

fn project_geometry(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ProjectGeometryArgs = decode_args(METHOD_SKETCH_PROJECT, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let refs = require_non_empty_refs(args.refs)?;
    let sketch = ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?;
    let target_plane = current_plane(ctx, sketch)?;
    let (created, every_ref_projected) = project_all_refs(ctx, sk_id, target_plane, &refs)?;
    encode_reply(&ProjectGeometryResult {
        created: Some(created),
        healthy: every_ref_projected,
    })
}

fn require_non_empty_refs(refs: Option<Vec<String>>) -> Result<Vec<String>, Error> {
    let list = refs.unwrap_or_default();
    if list.is_empty() {
        return Err(Error(
            "refs []: expected at least one geometry reference".into(),
        ));
    }
    Ok(list)
}

fn project_all_refs(
    ctx: &mut SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    plane: crate::sketch::SketchPlane,
    refs: &[String],
) -> Result<(Vec<u64>, bool), Error> {
    let mut geom = clone_geom(ctx, sk_id)?;
    let (created, projections, every_ref_projected) =
        collect_projected_refs(ctx, plane, &mut geom, refs)?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    ctx.sketches
        .append_geometry_projections(sk_id, projections)
        .map_err(|e| Error(e.to_string()))?;
    Ok((created, every_ref_projected))
}

fn collect_projected_refs(
    ctx: &mut SketchWireContext<'_>,
    plane: crate::sketch::SketchPlane,
    geom: &mut Sketch2D,
    refs: &[String],
) -> Result<(Vec<u64>, Vec<SketchGeometryProjection>, bool), Error> {
    let (mut created, mut projections, mut all_ok) = (Vec::new(), Vec::new(), true);
    for r in refs {
        let (ids, source) = projection_curves::project_single_ref(ctx, plane, geom, r)?;
        all_ok &= !ids.is_empty();
        ground_projected_batch(ctx.allocator, geom, &ids, &source, &mut projections)?;
        created.extend(ids);
    }
    Ok((created, projections, all_ok))
}

fn ground_projected_batch(
    allocator: &mut oblikovati_foundation::RecipeIdAllocator,
    geom: &mut Sketch2D,
    ids: &[u64],
    source: &SketchProjectionSource,
    out: &mut Vec<SketchGeometryProjection>,
) -> Result<(), Error> {
    for &raw_id in ids {
        let entity = SketchEntityId(raw_id);
        out.push(ground_projected_entity(
            allocator,
            geom,
            entity,
            source.clone(),
        )?);
    }
    Ok(())
}

fn ground_projected_entity(
    allocator: &mut oblikovati_foundation::RecipeIdAllocator,
    geom: &mut Sketch2D,
    entity: SketchEntityId,
    source: SketchProjectionSource,
) -> Result<SketchGeometryProjection, Error> {
    let (points, relation) = projected_ground_relation(geom, entity)?;
    let raw = allocator
        .allocate()
        .map_err(|e| Error(format!("allocate projection ground id: {e}")))?;
    let cid = SketchConstraintId(raw);
    geom.add_constraint(cid, relation)
        .map_err(|e| Error(format!("ground projected entity {}: {e}", entity.0)))?;
    Ok(SketchGeometryProjection {
        entity,
        points,
        ground_constraint: Some(cid),
        source,
    })
}

fn projected_ground_relation(
    geom: &Sketch2D,
    entity: SketchEntityId,
) -> Result<(Vec<SketchEntityId>, PlanarConstraint), Error> {
    if let Ok(circle) = geom.circle(entity) {
        return projected_circle_ground(geom, entity, *circle);
    }
    let point_ids = projected_entity_point_ids(geom, entity)?;
    let points: Vec<SketchPoint2D> = point_ids
        .iter()
        .map(|&id| geom.point(id).copied().map_err(|e| Error(e.to_string())))
        .collect::<Result<_, _>>()?;
    Ok((point_ids, PlanarConstraint::Ground { points }))
}

fn projected_circle_ground(
    geom: &Sketch2D,
    entity: SketchEntityId,
    circle: crate::sketch::SketchCircle2D,
) -> Result<(Vec<SketchEntityId>, PlanarConstraint), Error> {
    let center = geom
        .point(circle.center)
        .map_err(|e| Error(e.to_string()))?;
    let rel = PlanarConstraint::FixCircle {
        circle: entity,
        center: center.position,
        radius: circle.radius,
    };
    Ok((vec![circle.center], rel))
}

fn projected_entity_point_ids(
    geom: &Sketch2D,
    entity: SketchEntityId,
) -> Result<Vec<SketchEntityId>, Error> {
    find_entity_point_ids(geom, entity).ok_or_else(|| {
        Error(format!(
            "projected entity {}: expected owned point, line, circle, arc, spline, or ellipse",
            entity.0
        ))
    })
}

fn find_entity_point_ids(geom: &Sketch2D, entity: SketchEntityId) -> Option<Vec<SketchEntityId>> {
    if geom.point(entity).is_ok() {
        Some(vec![entity])
    } else if let Ok(line) = geom.line(entity) {
        Some(line.endpoints.to_vec())
    } else if let Ok(arc) = geom.arc(entity) {
        Some(vec![arc.center, arc.start, arc.end])
    } else if let Ok(spline) = geom.spline(entity) {
        Some(spline.points().to_vec())
    } else {
        geom.ellipse(entity).ok().map(|e| vec![e.center()])
    }
}

fn set_spline_handle(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSplineHandleArgs = decode_args(METHOD_SKETCH_SET_SPLINE_HANDLE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let mut geom = clone_geom(ctx, sk_id)?;
    let info = if args.active {
        attach_spline_handle(ctx.allocator, &mut geom, &args)?
    } else {
        detach_spline_handle(&mut geom, &args)?
    };
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&info)
}

fn attach_spline_handle(
    allocator: &mut oblikovati_foundation::RecipeIdAllocator,
    geom: &mut Sketch2D,
    args: &SetSplineHandleArgs,
) -> Result<SplineHandleInfo, Error> {
    let parent = SketchEntityId(args.spline);
    let _ = geom.spline(parent).map_err(|e| Error(e.to_string()))?;
    let end_id = alloc_entity(allocator)?;
    let tangent = extract_unit_dir(args.tangent.as_deref());
    let weight = if args.weight > 0.0 { args.weight } else { 1.0 };
    geom.add_defining_point(end_id, [tangent[0] * weight, tangent[1] * weight])
        .map_err(|e| Error(e.to_string()))?;
    insert_handle_record(geom, parent, end_id, args)?;
    Ok(SplineHandleInfo {
        handle_id: end_id.0,
        tangent: Some(tangent.to_vec()),
        weight,
    })
}

/// An inactive handle has no identity, thus the reply is empty, as for a 3D sketch.
fn detach_spline_handle(
    geom: &mut Sketch2D,
    args: &SetSplineHandleArgs,
) -> Result<SplineHandleInfo, Error> {
    let parent = SketchEntityId(args.spline);
    geom.remove_spline_handle(parent, args.fit_point_index.max(0) as usize)
        .map_err(|e| Error(e.to_string()))?;
    Ok(SplineHandleInfo::default())
}

fn insert_handle_record(
    geom: &mut Sketch2D,
    parent: SketchEntityId,
    end_id: SketchEntityId,
    args: &SetSplineHandleArgs,
) -> Result<(), Error> {
    let mut handle =
        SketchSplineHandle2D::new(parent, args.fit_point_index.max(0) as usize, end_id)
            .map_err(|e| Error(e.to_string()))?;
    handle.set_mode(SketchSplineHandleMode::Curvature);
    geom.add_spline_handle(handle)
        .map_err(|e| Error(e.to_string()))
}

fn reference_key(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SketchArgs = decode_args(METHOD_SKETCH_REFERENCE_KEY, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let index = DocumentSketchReferenceIndex::new(ctx.sketches, ctx.guid)
        .map_err(|e| Error(e.to_string()))?;
    let key = index.sketch_key(sk_id).map_err(|e| Error(e.to_string()))?;
    encode_reply(&SketchReferenceKeyResult { reference_key: key })
}

fn resolve_reference(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ResolveSketchReferenceArgs = decode_args(METHOD_SKETCH_RESOLVE_REFERENCE, request)?;
    let index = DocumentSketchReferenceIndex::new(ctx.sketches, ctx.guid)
        .map_err(|e| Error(e.to_string()))?;
    let reply = match index.resolve(&args.reference_key) {
        Some(target) => map_reference_target(ctx.sketches, target)?,
        None => ResolveSketchReferenceResult::default(),
    };
    encode_reply(&reply)
}

fn map_reference_target(
    sketches: &DocumentSketches,
    target: SketchReferenceTarget,
) -> Result<ResolveSketchReferenceResult, Error> {
    let sketch_index = sketches
        .wire_index(target.sketch)
        .map_err(|cause| Error(cause.to_string()))?;
    let (kind, entity_id) = match target.entity {
        Some(entity) => ("entity", entity.0),
        None => ("sketch", 0),
    };
    Ok(ResolveSketchReferenceResult {
        found: true,
        kind: kind.into(),
        sketch_index,
        entity_id,
    })
}

fn clone_geom(ctx: &SketchWireContext<'_>, id: DocumentSketchId) -> Result<Sketch2D, Error> {
    Ok(ctx
        .sketches
        .get(id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone())
}

fn extract_unit_dir(raw: Option<&[f64]>) -> [f64; 2] {
    if let Some([x, y, ..]) = raw {
        let len = x.hypot(*y);
        if len > 0.0 && len.is_finite() {
            return [*x / len, *y / len];
        }
    }
    [1.0, 0.0]
}
