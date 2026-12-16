// SPDX-License-Identifier: GPL-2.0-only
//! Sketch associative entity, projection, silhouette, spline handle, and reference key wire handlers.

use super::{
    SketchWireContext, alloc_entity, base_plane_for_sketch, decode_args, encode_reply,
    parse_length_cm, resolve_sketch_id,
};
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketchReferenceIndex, SketchReferenceTarget},
    sketch::{
        Sketch2D, SketchEllipse2D, SketchEntityId, SketchPlane, SketchSplineHandle2D,
        SketchSplineHandleMode,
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
        METHOD_SKETCH_PROJECT_SILHOUETTE => project_silhouette(ctx, request),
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
    match args.kind.trim().to_ascii_lowercase().as_str() {
        "point" => add_point_entity(ctx, geom, &pts),
        "line" => add_line_entity(ctx, geom, &pts, args.construction),
        "circle" => add_circle_entity(ctx, geom, &pts, &args.radius),
        "arc" => add_arc_entity(ctx, geom, &pts, args.ccw),
        "ellipse" => add_ellipse_entity(ctx, geom, &pts, args),
        "polyline" | "rectangle" => add_polyline_entities(ctx, geom, &pts, args.closed),
        other => Err(Error(format!(
            "kind {other:?}: expected one of point, line, circle, arc, ellipse, polyline, rectangle"
        ))),
    }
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
    if pts.len() < 2 {
        return Err(Error(format!(
            "points len {}: expected at least 2 [x, y] points for kind \"line\"",
            pts.len()
        )));
    }
    let p0 = alloc_entity(ctx.allocator)?;
    let p1 = alloc_entity(ctx.allocator)?;
    let line = alloc_entity(ctx.allocator)?;
    geom.add_point(p0, pts[0])
        .map_err(|e| Error(e.to_string()))?;
    geom.add_point(p1, pts[1])
        .map_err(|e| Error(e.to_string()))?;
    geom.add_line(line, [p0, p1])
        .map_err(|e| Error(e.to_string()))?;
    if construction {
        let _ = geom.set_curve_construction(&[line], true);
    }
    Ok(vec![line.0])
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
    let cid = alloc_entity(ctx.allocator)?;
    let circle_id = alloc_entity(ctx.allocator)?;
    geom.add_point(cid, center)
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
    let c = alloc_entity(ctx.allocator)?;
    let s = alloc_entity(ctx.allocator)?;
    let e = alloc_entity(ctx.allocator)?;
    let arc = alloc_entity(ctx.allocator)?;
    geom.add_point(c, pts[0])
        .map_err(|err| Error(err.to_string()))?;
    geom.add_point(s, pts[1])
        .map_err(|err| Error(err.to_string()))?;
    geom.add_point(e, pts[2])
        .map_err(|err| Error(err.to_string()))?;
    geom.add_arc(arc, c, [s, e], ccw)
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
    let cid = alloc_entity(ctx.allocator)?;
    let eid = alloc_entity(ctx.allocator)?;
    let axis = extract_unit_dir(args.axis.as_deref());
    geom.add_point(cid, center)
        .map_err(|e| Error(e.to_string()))?;
    let ellipse =
        SketchEllipse2D::new(eid, cid, axis, [rx, ry]).map_err(|e| Error(e.to_string()))?;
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
        geom.add_point(id, p).map_err(|e| Error(e.to_string()))?;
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
        let lid = alloc_entity(ctx.allocator)?;
        geom.add_line(lid, [pair[0], pair[1]])
            .map_err(|e| Error(e.to_string()))?;
        created.push(lid.0);
    }
    if closed && pt_ids.len() >= 3 {
        let lid = alloc_entity(ctx.allocator)?;
        geom.add_line(lid, [*pt_ids.last().unwrap(), pt_ids[0]])
            .map_err(|e| Error(e.to_string()))?;
        created.push(lid.0);
    }
    Ok(created)
}

fn project_geometry(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ProjectGeometryArgs = decode_args(METHOD_SKETCH_PROJECT, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let refs = args.refs.unwrap_or_default();
    if refs.is_empty() {
        return Err(Error(
            "refs []: expected at least one geometry reference".into(),
        ));
    }
    let target_plane =
        base_plane_for_sketch(ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?);
    let mut geom = clone_geom(ctx, sk_id)?;
    let mut created = Vec::new();
    for r in &refs {
        let projected = project_single_ref(ctx, target_plane, &mut geom, r)?;
        created.extend(projected);
    }
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&ProjectGeometryResult {
        created: Some(created),
        healthy: true,
    })
}

fn project_single_ref(
    ctx: &mut SketchWireContext<'_>,
    target_plane: SketchPlane,
    dst: &mut Sketch2D,
    raw_ref: &str,
) -> Result<Vec<u64>, Error> {
    let trimmed = raw_ref.trim();
    if trimmed.is_empty() {
        return Err(Error(format!(
            "ref {raw_ref:?}: expected non-empty geometry reference"
        )));
    }
    if trimmed.eq_ignore_ascii_case("origin") || trimmed.starts_with("origin/") {
        let pt2d = target_plane
            .to_sketch([0.0, 0.0, 0.0])
            .map_err(|e| Error(e.to_string()))?;
        return add_point_entity(ctx, dst, &[pt2d]);
    }
    project_entity_ref(ctx, target_plane, dst, trimmed)
}

fn project_entity_ref(
    ctx: &mut SketchWireContext<'_>,
    target_plane: SketchPlane,
    dst: &mut Sketch2D,
    trimmed: &str,
) -> Result<Vec<u64>, Error> {
    let entity_id = trimmed
        .rsplit(['/', ':'])
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .map(SketchEntityId);
    let Some(eid) = entity_id else {
        return Err(Error(format!(
            "ref {trimmed:?}: expected \"origin\" or entity reference ending in numeric id"
        )));
    };
    project_found_entity(ctx, target_plane, dst, eid, trimmed)
}

fn project_found_entity(
    ctx: &mut SketchWireContext<'_>,
    target_plane: SketchPlane,
    dst: &mut Sketch2D,
    eid: SketchEntityId,
    trimmed: &str,
) -> Result<Vec<u64>, Error> {
    for placed in ctx.sketches.sketches() {
        let src_plane = base_plane_for_sketch(placed);
        if let Ok(pt) = placed.geometry().point(eid) {
            let p3 = src_plane
                .to_model(pt.position)
                .map_err(|e| Error(e.to_string()))?;
            let p2 = target_plane
                .to_sketch(p3)
                .map_err(|e| Error(e.to_string()))?;
            return add_point_entity(ctx, dst, &[p2]);
        }
        if let Ok(line) = placed.geometry().line(eid) {
            let a = project_2d_between(
                src_plane,
                target_plane,
                placed.geometry(),
                line.endpoints[0],
            )?;
            let b = project_2d_between(
                src_plane,
                target_plane,
                placed.geometry(),
                line.endpoints[1],
            )?;
            return add_line_entity(ctx, dst, &[a, b], false);
        }
    }
    Err(Error(format!(
        "ref {trimmed:?} (entity {}): expected existing sketch entity id",
        eid.0
    )))
}

fn project_2d_between(
    src_plane: SketchPlane,
    dst_plane: SketchPlane,
    geom: &Sketch2D,
    pid: SketchEntityId,
) -> Result<[f64; 2], Error> {
    let p2 = geom.point(pid).map_err(|e| Error(e.to_string()))?.position;
    let p3 = src_plane.to_model(p2).map_err(|e| Error(e.to_string()))?;
    dst_plane.to_sketch(p3).map_err(|e| Error(e.to_string()))
}

fn project_silhouette(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ProjectSilhouetteArgs = decode_args(METHOD_SKETCH_PROJECT_SILHOUETTE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let face = args.face_ref.trim();
    if face.is_empty() {
        return Err(Error(format!(
            "faceRef {:?}: expected non-empty face reference",
            args.face_ref
        )));
    }
    let plane = base_plane_for_sketch(ctx.sketches.get(sk_id).map_err(|e| Error(e.to_string()))?);
    let projected = project_proximity_point(plane, args.proximity_point.as_deref())?;
    let mut geom = clone_geom(ctx, sk_id)?;
    let created = add_point_entity(ctx, &mut geom, &[projected])?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&ProjectGeometryResult {
        created: Some(created),
        healthy: true,
    })
}

fn project_proximity_point(plane: SketchPlane, raw: Option<&[f64]>) -> Result<[f64; 2], Error> {
    match raw {
        Some([x, y, z, ..]) if x.is_finite() && y.is_finite() && z.is_finite() => plane
            .to_sketch([*x, *y, *z])
            .map_err(|e| Error(e.to_string())),
        Some([x, y]) if x.is_finite() && y.is_finite() => Ok([*x, *y]),
        None | Some([]) => plane
            .to_sketch([0.0, 0.0, 0.0])
            .map_err(|e| Error(e.to_string())),
        other => Err(Error(format!(
            "proximityPoint {other:?}: expected finite [x, y] or [x, y, z]"
        ))),
    }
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
    geom.add_point(end_id, [tangent[0] * weight, tangent[1] * weight])
        .map_err(|e| Error(e.to_string()))?;
    let mut handle =
        SketchSplineHandle2D::new(parent, args.fit_point_index.max(0) as usize, end_id)
            .map_err(|e| Error(e.to_string()))?;
    handle.set_mode(if args.active {
        SketchSplineHandleMode::Curvature
    } else {
        SketchSplineHandleMode::Standard
    });
    geom.add_spline_handle(handle)
        .map_err(|e| Error(e.to_string()))?;
    Ok(SplineHandleInfo {
        handle_id: end_id.0,
        tangent: Some(tangent.to_vec()),
        weight,
    })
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
