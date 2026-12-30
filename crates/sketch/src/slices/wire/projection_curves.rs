// SPDX-License-Identifier: GPL-2.0-only
//! 2D sketch entity and 3D B-Rep curve/face projection onto target [`SketchPlane`]s (#4306).

use super::{
    SketchWireContext, alloc_entity, current_plane, projection_axes, projection_conics as conics,
};
use crate::{
    document_sketch::{DocumentSketchId, SketchProjectionSource},
    feature::FeatureId,
    sketch::{
        Sketch2D, SketchEllipse2D, SketchEntityId, SketchPlane, SketchSpline2D, SketchSplineKind,
    },
};
use oblikovati_api::Error;

// tol:geometric — minimum 2D chord / radius threshold (cm) before collapsing to a point or line.
pub(super) const PROJ_MIN_LEN_CM: f64 = 1.0e-5;
// tol:geometric — collinearity chord deviation tolerance (cm) for projected 3D polylines.
pub(super) const PROJ_COLLINEAR_TOL_CM: f64 = 1.0e-4;

pub(super) fn project_single_ref(
    ctx: &mut SketchWireContext<'_>,
    target_plane: SketchPlane,
    dst: &mut Sketch2D,
    raw_ref: &str,
) -> Result<(Vec<u64>, SketchProjectionSource), Error> {
    let trimmed = validate_non_empty_ref(raw_ref)?;
    if let Some(projected) = project_origin_ref(ctx, target_plane, dst, trimmed)? {
        return Ok(projected);
    }
    if let Some(polylines) = ctx.host.brep_polylines.get(trimmed).cloned()
        && !polylines.is_empty()
    {
        return project_brep_ref(ctx, target_plane, dst, trimmed, &polylines);
    }
    project_sketch_entity_ref(ctx, target_plane, dst, trimmed)
}

/// An axis or the center point of the origin; `None` for each other reference.
fn project_origin_ref(
    ctx: &mut SketchWireContext<'_>,
    target_plane: SketchPlane,
    dst: &mut Sketch2D,
    trimmed: &str,
) -> Result<Option<(Vec<u64>, SketchProjectionSource)>, Error> {
    if let Some(axis) = projection_axes::origin_axis(trimmed) {
        let ids = projection_axes::project_axis(ctx, target_plane, dst, axis)?;
        return Ok(Some((ids, SketchProjectionSource::OriginAxis(axis))));
    }
    if ["origin", "origin/center"].contains(&trimmed.to_ascii_lowercase().as_str()) {
        let ids = project_model_point(ctx, target_plane, dst, [0.0, 0.0, 0.0])?;
        return Ok(Some((ids, SketchProjectionSource::OriginCenterPoint)));
    }
    Ok(None)
}

fn project_brep_ref(
    ctx: &mut SketchWireContext<'_>,
    target_plane: SketchPlane,
    dst: &mut Sketch2D,
    trimmed: &str,
    polylines: &[Vec<[f64; 3]>],
) -> Result<(Vec<u64>, SketchProjectionSource), Error> {
    let ids = project_brep_polylines(ctx, target_plane, dst, polylines)?;
    let (feature, key) = (FeatureId(0), trimmed.as_bytes().to_vec());
    let source = match trimmed.starts_with("vertex:") {
        true => SketchProjectionSource::SolidVertex { feature, key },
        false => SketchProjectionSource::SolidEdge { feature, key },
    };
    Ok((ids, source))
}

fn validate_non_empty_ref(raw_ref: &str) -> Result<&str, Error> {
    let trimmed = raw_ref.trim();
    if trimmed.is_empty() {
        return Err(Error(format!(
            "ref {raw_ref:?}: expected non-empty geometry reference"
        )));
    }
    Ok(trimmed)
}

fn project_model_point(
    ctx: &mut SketchWireContext<'_>,
    target_plane: SketchPlane,
    dst: &mut Sketch2D,
    p3: [f64; 3],
) -> Result<Vec<u64>, Error> {
    let p2 = target_plane
        .to_sketch(p3)
        .map_err(|e| Error(e.to_string()))?;
    insert_point(ctx, dst, p2)
}

fn project_brep_polylines(
    ctx: &mut SketchWireContext<'_>,
    target_plane: SketchPlane,
    dst: &mut Sketch2D,
    polylines: &[Vec<[f64; 3]>],
) -> Result<Vec<u64>, Error> {
    let mut created = Vec::new();
    for line3d in polylines {
        let pts2 = dedup_projected_polyline(target_plane, line3d)?;
        created.extend(insert_projected_polyline(ctx, dst, &pts2)?);
    }
    Ok(created)
}

fn dedup_projected_polyline(
    target_plane: SketchPlane,
    line3d: &[[f64; 3]],
) -> Result<Vec<[f64; 2]>, Error> {
    let mut pts2: Vec<[f64; 2]> = Vec::with_capacity(line3d.len());
    for &p3 in line3d {
        let p2 = target_plane
            .to_sketch(p3)
            .map_err(|e| Error(e.to_string()))?;
        if pts2
            .last()
            .is_none_or(|prev| dist2(*prev, p2) >= PROJ_MIN_LEN_CM)
        {
            pts2.push(p2);
        }
    }
    Ok(pts2)
}

pub(super) fn insert_projected_polyline(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    pts2: &[[f64; 2]],
) -> Result<Vec<u64>, Error> {
    match pts2 {
        [] => Ok(Vec::new()),
        [only] => insert_point(ctx, dst, *only),
        [first, .., last] if pts2.len() == 2 || is_collinear_2d(pts2) => {
            insert_line_or_point(ctx, dst, *first, *last)
        }
        _ => insert_projected_spline(ctx, dst, pts2),
    }
}

fn insert_projected_spline(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    pts2: &[[f64; 2]],
) -> Result<Vec<u64>, Error> {
    let closed = pts2.len() >= 4 && dist2(pts2[0], pts2[pts2.len() - 1]) < PROJ_COLLINEAR_TOL_CM;
    let fit = if closed {
        &pts2[..pts2.len() - 1]
    } else {
        pts2
    };
    let kind = SketchSplineKind::Fit {
        method: oblikovati_api::types::SPLINE_FIT_SMOOTH,
    };
    insert_spline(ctx, dst, &downsample(fit, 16), closed, kind)
}

fn project_sketch_entity_ref(
    ctx: &mut SketchWireContext<'_>,
    target_plane: SketchPlane,
    dst: &mut Sketch2D,
    trimmed: &str,
) -> Result<(Vec<u64>, SketchProjectionSource), Error> {
    let eid = trimmed
        .rsplit(['/', ':'])
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .map(SketchEntityId)
        .ok_or_else(|| {
            Error(format!(
                "ref {trimmed:?}: expected \"origin\", B-Rep edge/face key, or sketch entity id"
            ))
        })?;
    project_found_entity(ctx, target_plane, dst, eid, trimmed)
}

fn project_found_entity(
    ctx: &mut SketchWireContext<'_>,
    target_plane: SketchPlane,
    dst: &mut Sketch2D,
    entity: SketchEntityId,
    trimmed: &str,
) -> Result<(Vec<u64>, SketchProjectionSource), Error> {
    if let Some((sketch, src_plane, src_geom)) = source_sketch(ctx, entity)?
        && let Some(ids) =
            try_project_from_sketch(ctx, src_plane, &src_geom, target_plane, dst, entity)?
    {
        return Ok((ids, SketchProjectionSource::SketchEntity { sketch, entity }));
    }
    Err(Error(format!(
        "ref {trimmed:?} (entity {}): expected existing sketch entity or B-Rep reference",
        entity.0
    )))
}

/// The sketch id, plane, and geometry of the sketch that owns the entity.
fn source_sketch(
    ctx: &SketchWireContext<'_>,
    eid: SketchEntityId,
) -> Result<Option<(DocumentSketchId, SketchPlane, Sketch2D)>, Error> {
    let mut sketches = ctx.sketches.sketches().iter();
    let owner = sketches.find(|sketch| owns_entity(sketch.geometry(), eid));
    owner
        .map(|sketch| {
            Ok((
                sketch.id(),
                current_plane(ctx, sketch)?,
                sketch.geometry().clone(),
            ))
        })
        .transpose()
}

fn owns_entity(geometry: &Sketch2D, eid: SketchEntityId) -> bool {
    geometry.point(eid).is_ok()
        || geometry.line(eid).is_ok()
        || geometry.circle(eid).is_ok()
        || geometry.arc(eid).is_ok()
        || geometry.ellipse(eid).is_ok()
        || geometry.spline(eid).is_ok()
}

fn try_project_from_sketch(
    ctx: &mut SketchWireContext<'_>,
    src_plane: SketchPlane,
    src: &Sketch2D,
    dst_plane: SketchPlane,
    dst: &mut Sketch2D,
    eid: SketchEntityId,
) -> Result<Option<Vec<u64>>, Error> {
    if let Ok(pt) = src.point(eid) {
        let p2 = map_2d(src_plane, dst_plane, pt.position)?;
        return insert_point(ctx, dst, p2).map(Some);
    }
    if let Ok(line) = src.line(eid) {
        let a = map_point_id(src_plane, dst_plane, src, line.endpoints[0])?;
        let b = map_point_id(src_plane, dst_plane, src, line.endpoints[1])?;
        return insert_line_or_point(ctx, dst, a, b).map(Some);
    }
    try_project_curved_entity(ctx, src_plane, src, dst_plane, dst, eid)
}

fn try_project_curved_entity(
    ctx: &mut SketchWireContext<'_>,
    sp: SketchPlane,
    src: &Sketch2D,
    dp: SketchPlane,
    dst: &mut Sketch2D,
    eid: SketchEntityId,
) -> Result<Option<Vec<u64>>, Error> {
    if let Ok(c) = src.circle(eid) {
        return conics::project_circle(ctx, sp, src, dp, dst, *c).map(Some);
    }
    if let Ok(a) = src.arc(eid) {
        return conics::project_arc(ctx, sp, src, dp, dst, *a).map(Some);
    }
    try_project_ellipse_or_spline(ctx, sp, src, dp, dst, eid)
}

fn try_project_ellipse_or_spline(
    ctx: &mut SketchWireContext<'_>,
    sp: SketchPlane,
    src: &Sketch2D,
    dp: SketchPlane,
    dst: &mut Sketch2D,
    eid: SketchEntityId,
) -> Result<Option<Vec<u64>>, Error> {
    if let Ok(e) = src.ellipse(eid) {
        return conics::project_ellipse(ctx, sp, src, dp, dst, e).map(Some);
    }
    if let Ok(s) = src.spline(eid) {
        return project_spline(ctx, sp, src, dp, dst, s).map(Some);
    }
    Ok(None)
}

fn project_spline(
    ctx: &mut SketchWireContext<'_>,
    src_plane: SketchPlane,
    src: &Sketch2D,
    dst_plane: SketchPlane,
    dst: &mut Sketch2D,
    spline: &SketchSpline2D,
) -> Result<Vec<u64>, Error> {
    let mut pts = Vec::with_capacity(spline.points().len());
    for &pid in spline.points() {
        pts.push(map_point_id(src_plane, dst_plane, src, pid)?);
    }
    insert_spline(ctx, dst, &pts, spline.closed(), spline.kind())
}

pub(super) fn map_point_id(
    src_plane: SketchPlane,
    dst_plane: SketchPlane,
    src: &Sketch2D,
    pid: SketchEntityId,
) -> Result<[f64; 2], Error> {
    let pos = src.point(pid).map_err(|e| Error(e.to_string()))?.position;
    map_2d(src_plane, dst_plane, pos)
}

pub(super) fn map_2d(
    src_plane: SketchPlane,
    dst_plane: SketchPlane,
    p2: [f64; 2],
) -> Result<[f64; 2], Error> {
    let p3 = src_plane.to_model(p2).map_err(|e| Error(e.to_string()))?;
    dst_plane.to_sketch(p3).map_err(|e| Error(e.to_string()))
}

pub(super) fn insert_point(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    pos: [f64; 2],
) -> Result<Vec<u64>, Error> {
    let id = alloc_entity(ctx.allocator)?;
    dst.add_point(id, pos).map_err(|e| Error(e.to_string()))?;
    Ok(vec![id.0])
}

fn add_def_point(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    pos: [f64; 2],
) -> Result<SketchEntityId, Error> {
    let id = alloc_entity(ctx.allocator)?;
    dst.add_defining_point(id, pos)
        .map_err(|e| Error(e.to_string()))?;
    Ok(id)
}

pub(super) fn insert_line_or_point(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    a: [f64; 2],
    b: [f64; 2],
) -> Result<Vec<u64>, Error> {
    if dist2(a, b) < PROJ_MIN_LEN_CM {
        return insert_point(ctx, dst, a);
    }
    let (p0, p1) = (add_def_point(ctx, dst, a)?, add_def_point(ctx, dst, b)?);
    let lid = alloc_entity(ctx.allocator)?;
    dst.add_line(lid, [p0, p1])
        .map_err(|e| Error(e.to_string()))?;
    Ok(vec![lid.0])
}

pub(super) fn insert_circle(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    center: [f64; 2],
    radius: f64,
) -> Result<Vec<u64>, Error> {
    let (cid, id) = (alloc_entity(ctx.allocator)?, alloc_entity(ctx.allocator)?);
    dst.add_defining_point(cid, center)
        .map_err(|e| Error(e.to_string()))?;
    dst.add_circle(id, cid, radius)
        .map_err(|e| Error(e.to_string()))?;
    Ok(vec![id.0])
}

pub(super) fn insert_arc(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    center: [f64; 2],
    start: [f64; 2],
    end: [f64; 2],
    ccw: bool,
) -> Result<Vec<u64>, Error> {
    let c = add_def_point(ctx, dst, center)?;
    let s = add_def_point(ctx, dst, start)?;
    let e = add_def_point(ctx, dst, end)?;
    let aid = alloc_entity(ctx.allocator)?;
    dst.add_arc(aid, c, [s, e], ccw)
        .map_err(|err| Error(err.to_string()))?;
    Ok(vec![aid.0])
}

pub(super) fn insert_ellipse(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    center: [f64; 2],
    axis: [f64; 2],
    radii: [f64; 2],
) -> Result<Vec<u64>, Error> {
    let (cid, eid) = (alloc_entity(ctx.allocator)?, alloc_entity(ctx.allocator)?);
    dst.add_defining_point(cid, center)
        .map_err(|e| Error(e.to_string()))?;
    let ellipse = SketchEllipse2D::new(eid, cid, axis, radii).map_err(|e| Error(e.to_string()))?;
    dst.add_ellipse(ellipse).map_err(|e| Error(e.to_string()))?;
    Ok(vec![eid.0])
}

pub(super) fn insert_spline(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    pts: &[[f64; 2]],
    closed: bool,
    kind: SketchSplineKind,
) -> Result<Vec<u64>, Error> {
    if pts.len() < 2 {
        return Err(Error(format!(
            "spline points len {}: expected at least 2 [x, y] points",
            pts.len()
        )));
    }
    let pt_ids = add_def_points(ctx, dst, pts)?;
    let sid = alloc_entity(ctx.allocator)?;
    let spline =
        SketchSpline2D::new(sid, pt_ids, closed, kind).map_err(|e| Error(e.to_string()))?;
    dst.add_spline(spline).map_err(|e| Error(e.to_string()))?;
    Ok(vec![sid.0])
}

fn add_def_points(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    pts: &[[f64; 2]],
) -> Result<Vec<SketchEntityId>, Error> {
    pts.iter().map(|&p| add_def_point(ctx, dst, p)).collect()
}

fn is_collinear_2d(pts: &[[f64; 2]]) -> bool {
    let (Some(&a), Some(&b)) = (pts.first(), pts.last()) else {
        return true;
    };
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = dx.hypot(dy);
    len >= PROJ_MIN_LEN_CM
        && pts.iter().all(|&p| {
            ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len <= PROJ_COLLINEAR_TOL_CM
        })
}

fn downsample(pts: &[[f64; 2]], max_pts: usize) -> Vec<[f64; 2]> {
    if pts.len() <= max_pts {
        return pts.to_vec();
    }
    let last = pts.len() - 1;
    (0..max_pts)
        .map(|i| pts[(i * last) / (max_pts - 1)])
        .collect()
}

pub(super) fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
