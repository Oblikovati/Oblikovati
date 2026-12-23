// SPDX-License-Identifier: GPL-2.0-only
//! Sketch associative entity, projection, silhouette, spline handle, and reference key wire handlers.

use super::{
    SketchWireContext, alloc_entity, base_plane_for_sketch, decode_args, encode_reply,
    parse_length_cm, projection_curves, resolve_sketch_id, silhouette,
};
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketchReferenceIndex, SketchReferenceTarget},
    sketch::{
        Sketch2D, SketchEllipse2D, SketchEntityId, SketchSplineHandle2D, SketchSplineHandleMode,
        SketchSplineKind,
    },
};
use oblikovati_api::{Error, wire::*};

pub(super) fn dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY => add_associative_entity(ctx, request),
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

fn add_associative_entity(
    ctx: &mut SketchWireContext<'_>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: AddSketchEntityArgs = decode_args(METHOD_SKETCH_ADD_ASSOCIATIVE_ENTITY, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let mut geom = clone_geom(ctx, sk_id)?;
    let created = create_entity_by_kind(ctx, &mut geom, &args)?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&AddSketchEntityResult {
        entity_id: created.first().copied().unwrap_or(0),
        kind: args.kind,
        entity_i_ds: (created.len() > 1).then_some(created),
        ..AddSketchEntityResult::default()
    })
}

fn create_entity_by_kind(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    args: &AddSketchEntityArgs,
) -> Result<Vec<u64>, Error> {
    let pts = extract_points(args.points.as_deref())?;
    let kind = args.kind.trim().to_ascii_lowercase();
    if let Some(ids) = try_create_basic_entity(ctx, geom, &kind, &pts, args)? {
        return Ok(ids);
    }
    create_complex_entity(ctx, geom, &kind, &pts, args)
}

fn try_create_basic_entity(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    kind: &str,
    pts: &[[f64; 2]],
    args: &AddSketchEntityArgs,
) -> Result<Option<Vec<u64>>, Error> {
    match kind {
        "point" => add_point_entity(ctx, geom, pts).map(Some),
        "line" => add_line_entity(ctx, geom, pts, args.construction).map(Some),
        "circle" => add_circle_entity(ctx, geom, pts, &args.radius).map(Some),
        "arc" => add_arc_entity(ctx, geom, pts, args.ccw).map(Some),
        "ellipse" => add_ellipse_entity(ctx, geom, pts, args).map(Some),
        _ => Ok(None),
    }
}

fn create_complex_entity(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    kind: &str,
    pts: &[[f64; 2]],
    args: &AddSketchEntityArgs,
) -> Result<Vec<u64>, Error> {
    match kind {
        "spline" => {
            let fit = SketchSplineKind::Fit {
                method: oblikovati_api::types::SPLINE_FIT_SMOOTH,
            };
            add_spline_by_kind(ctx, geom, pts, args.closed, fit)
        }
        "controlspline" => {
            add_spline_by_kind(ctx, geom, pts, args.closed, SketchSplineKind::Control)
        }
        "polyline" | "rectangle" => add_polyline_entities(ctx, geom, pts, args.closed),
        other => Err(Error(format!(
            "kind {other:?}: expected point, line, circle, arc, ellipse, spline, polyline, or rectangle"
        ))),
    }
}

fn add_spline_by_kind(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    pts: &[[f64; 2]],
    closed: bool,
    kind: SketchSplineKind,
) -> Result<Vec<u64>, Error> {
    projection_curves::insert_spline(ctx, geom, pts, closed, kind)
}

fn add_point_entity(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    pts: &[[f64; 2]],
) -> Result<Vec<u64>, Error> {
    let pos = *pts.first().ok_or_else(|| {
        Error("points []: expected at least 1 [x, y] point for kind \"point\"".into())
    })?;
    let id = alloc_entity(ctx.allocator)?;
    geom.add_point(id, pos).map_err(|e| Error(e.to_string()))?;
    Ok(vec![id.0])
}

fn add_line_entity(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    pts: &[[f64; 2]],
    construction: bool,
) -> Result<Vec<u64>, Error> {
    require_min_points(pts, 2, "line")?;
    let ends = add_curve_points(ctx, geom, &pts[..2])?;
    let line = alloc_entity(ctx.allocator)?;
    geom.add_line(line, [ends[0], ends[1]])
        .map_err(|e| Error(e.to_string()))?;
    if construction {
        geom.set_curve_construction(&[line], true)
            .map_err(|e| Error(format!("line {}: set construction: {e}", line.0)))?;
    }
    Ok(vec![line.0])
}

fn require_min_points(pts: &[[f64; 2]], min: usize, kind: &str) -> Result<(), Error> {
    if pts.len() < min {
        return Err(Error(format!(
            "points len {}: expected at least {min} [x, y] points for kind {kind:?}",
            pts.len()
        )));
    }
    Ok(())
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

fn add_circle_entity(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    pts: &[[f64; 2]],
    radius_expr: &str,
) -> Result<Vec<u64>, Error> {
    let center = *pts
        .first()
        .ok_or_else(|| Error("points []: expected center [x, y] for kind \"circle\"".into()))?;
    let radius = parse_length_cm(radius_expr, &ctx.units, 0.0)?;
    if !radius.is_finite() || radius <= 0.0 {
        return Err(Error(format!(
            "radius {radius_expr:?} ({radius}): expected positive finite length"
        )));
    }
    let (cid, circle_id) = (alloc_entity(ctx.allocator)?, alloc_entity(ctx.allocator)?);
    geom.add_defining_point(cid, center)
        .map_err(|e| Error(e.to_string()))?;
    geom.add_circle(circle_id, cid, radius)
        .map_err(|e| Error(e.to_string()))?;
    Ok(vec![circle_id.0])
}

fn add_arc_entity(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    pts: &[[f64; 2]],
    ccw: bool,
) -> Result<Vec<u64>, Error> {
    if pts.len() < 3 {
        return Err(Error(format!(
            "points len {}: expected 3 [x, y] points (center, start, end) for kind \"arc\"",
            pts.len()
        )));
    }
    let ids = add_curve_points(ctx, geom, &pts[..3])?;
    let arc = alloc_entity(ctx.allocator)?;
    geom.add_arc(arc, ids[0], [ids[1], ids[2]], ccw)
        .map_err(|err| Error(err.to_string()))?;
    Ok(vec![arc.0])
}

fn add_ellipse_entity(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    pts: &[[f64; 2]],
    args: &AddSketchEntityArgs,
) -> Result<Vec<u64>, Error> {
    let center = *pts
        .first()
        .ok_or_else(|| Error("points []: expected center [x, y] for kind \"ellipse\"".into()))?;
    let rx = parse_length_cm(&args.major_radius, &ctx.units, 0.0)?;
    let ry = parse_length_cm(&args.minor_radius, &ctx.units, 0.0)?;
    if rx <= 0.0 || ry <= 0.0 {
        return Err(Error(format!(
            "majorRadius/minorRadius ({rx}, {ry}): expected positive lengths"
        )));
    }
    let (cid, eid) = (alloc_entity(ctx.allocator)?, alloc_entity(ctx.allocator)?);
    geom.add_defining_point(cid, center)
        .map_err(|e| Error(e.to_string()))?;
    let ellipse = SketchEllipse2D::new(eid, cid, extract_unit_dir(args.axis.as_deref()), [rx, ry])
        .map_err(|e| Error(e.to_string()))?;
    geom.add_ellipse(ellipse)
        .map_err(|e| Error(e.to_string()))?;
    Ok(vec![eid.0])
}

fn add_polyline_entities(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    pts: &[[f64; 2]],
    closed: bool,
) -> Result<Vec<u64>, Error> {
    if pts.len() < 2 {
        return Err(Error(format!(
            "points len {}: expected at least 2 points for polyline",
            pts.len()
        )));
    }
    let mut pt_ids = Vec::with_capacity(pts.len());
    for &p in pts {
        let id = alloc_entity(ctx.allocator)?;
        geom.add_defining_point(id, p)
            .map_err(|e| Error(e.to_string()))?;
        pt_ids.push(id);
    }
    connect_polyline_segments(ctx, geom, &pt_ids, closed)
}

fn connect_polyline_segments(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    pt_ids: &[SketchEntityId],
    closed: bool,
) -> Result<Vec<u64>, Error> {
    let mut created = Vec::new();
    for pair in pt_ids.windows(2) {
        created.push(insert_segment(ctx, geom, pair[0], pair[1])?);
    }
    if closed && pt_ids.len() >= 3 {
        created.push(insert_segment(
            ctx,
            geom,
            pt_ids[pt_ids.len() - 1],
            pt_ids[0],
        )?);
    }
    Ok(created)
}

fn insert_segment(
    ctx: &mut SketchWireContext<'_>,
    geom: &mut Sketch2D,
    a: SketchEntityId,
    b: SketchEntityId,
) -> Result<u64, Error> {
    let lid = alloc_entity(ctx.allocator)?;
    geom.add_line(lid, [a, b])
        .map_err(|e| Error(e.to_string()))?;
    Ok(lid.0)
}

fn project_geometry(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ProjectGeometryArgs = decode_args(METHOD_SKETCH_PROJECT, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let refs = require_non_empty_refs(args.refs)?;
    let target_plane =
        base_plane_for_sketch(ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?);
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
    let result = collect_projected_refs(ctx, plane, &mut geom, refs)?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    Ok(result)
}

fn collect_projected_refs(
    ctx: &mut SketchWireContext<'_>,
    plane: crate::sketch::SketchPlane,
    geom: &mut Sketch2D,
    refs: &[String],
) -> Result<(Vec<u64>, bool), Error> {
    let mut created = Vec::new();
    let mut every_ref_projected = true;
    for r in refs {
        let ids = projection_curves::project_single_ref(ctx, plane, geom, r)?;
        every_ref_projected &= !ids.is_empty();
        created.extend(ids);
    }
    Ok((created, every_ref_projected))
}

fn set_spline_handle(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetSplineHandleArgs = decode_args(METHOD_SKETCH_SET_SPLINE_HANDLE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let mut geom = clone_geom(ctx, sk_id)?;
    let info = attach_spline_handle(ctx.allocator, &mut geom, &args)?;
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

fn insert_handle_record(
    geom: &mut Sketch2D,
    parent: SketchEntityId,
    end_id: SketchEntityId,
    args: &SetSplineHandleArgs,
) -> Result<(), Error> {
    let mut handle =
        SketchSplineHandle2D::new(parent, args.fit_point_index.max(0) as usize, end_id)
            .map_err(|e| Error(e.to_string()))?;
    let mode = if args.active {
        SketchSplineHandleMode::Curvature
    } else {
        SketchSplineHandleMode::Standard
    };
    handle.set_mode(mode);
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
        Some(target) => map_reference_target(target),
        None => ResolveSketchReferenceResult::default(),
    };
    encode_reply(&reply)
}

fn map_reference_target(target: SketchReferenceTarget) -> ResolveSketchReferenceResult {
    match target.entity {
        Some(entity) => ResolveSketchReferenceResult {
            found: true,
            kind: "entity".into(),
            sketch_index: target.sketch.0 as i64,
            entity_id: entity.0,
        },
        None => ResolveSketchReferenceResult {
            found: true,
            kind: "sketch".into(),
            sketch_index: target.sketch.0 as i64,
            entity_id: 0,
        },
    }
}

fn clone_geom(ctx: &SketchWireContext<'_>, id: DocumentSketchId) -> Result<Sketch2D, Error> {
    Ok(ctx
        .sketches
        .get(id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone())
}

fn extract_points(raw: Option<&[Option<Vec<f64>>]>) -> Result<Vec<[f64; 2]>, Error> {
    let mut out = Vec::new();
    for entry in raw.unwrap_or_default() {
        match entry.as_deref() {
            Some([x, y, ..]) if x.is_finite() && y.is_finite() => out.push([*x, *y]),
            other => {
                return Err(Error(format!(
                    "point {other:?}: expected finite [x, y] pair"
                )));
            }
        }
    }
    Ok(out)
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
