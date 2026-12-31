// SPDX-License-Identifier: GPL-2.0-only
//! 2D sketch entity and 3D B-Rep curve/face projection onto target [`SketchPlane`]s (#4306).

use super::{SketchWireContext, alloc_entity, current_plane, projection_axes};
use crate::{
    document_sketch::{
        DocumentSketchId, SketchProjectionSource,
        projected_shape::{ProjectedShape, ProjectedSpline, SketchToPlane, shape_of_places},
        solid_projection_refresh::places_on_plane,
    },
    feature::FeatureId,
    sketch::{
        Sketch2D, SketchEllipse2D, SketchEntityId, SketchPlane, SketchSpline2D, SketchSplineKind,
    },
};
use oblikovati_api::Error;

pub(super) use crate::document_sketch::solid_projection_refresh::{
    PROJ_COLLINEAR_TOL_CM, PROJ_MIN_LEN_CM, distance as dist2,
};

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
        let places = places_on_plane(target_plane, line3d);
        let places = places.map_err(|e| Error(e.to_string()))?;
        if let Some(shape) = shape_of_places(&places) {
            created.extend(insert_shape(ctx, dst, shape)?);
        }
    }
    Ok(created)
}

fn insert_shape(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    shape: ProjectedShape,
) -> Result<Vec<u64>, Error> {
    match shape {
        ProjectedShape::Point(place) => insert_point(ctx, dst, place),
        ProjectedShape::Line([start, end]) => insert_line_or_point(ctx, dst, start, end),
        ProjectedShape::Circle { center, radius } => insert_circle(ctx, dst, center, radius),
        ProjectedShape::Arc(places, counter_clockwise) => {
            insert_arc(ctx, dst, places, counter_clockwise)
        }
        ProjectedShape::Ellipse(center, axis, radii) => {
            insert_ellipse(ctx, dst, center, axis, radii)
        }
        ProjectedShape::Spline(spline) => insert_projected_spline(ctx, dst, &spline),
    }
}

fn insert_projected_spline(
    ctx: &mut SketchWireContext<'_>,
    dst: &mut Sketch2D,
    spline: &ProjectedSpline,
) -> Result<Vec<u64>, Error> {
    let ids = insert_spline(ctx, dst, &spline.places, spline.closed, spline.kind)?;
    if spline.tension > 0 {
        let id = SketchEntityId(ids[0]);
        dst.set_spline_tension(id, spline.tension)
            .map_err(|e| Error(e.to_string()))?;
    }
    Ok(ids)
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
    if let Some((sketch, shape)) = shape_in_its_sketch(ctx, target_plane, entity)? {
        let ids = insert_shape(ctx, dst, shape)?;
        return Ok((ids, SketchProjectionSource::SketchEntity { sketch, entity }));
    }
    Err(Error(format!(
        "ref {trimmed:?} (entity {}): expected existing sketch entity or B-Rep reference",
        entity.0
    )))
}

/// The sketch that owns the entity, and the shape of the entity on the target plane.
fn shape_in_its_sketch(
    ctx: &SketchWireContext<'_>,
    target: SketchPlane,
    entity: SketchEntityId,
) -> Result<Option<(DocumentSketchId, ProjectedShape)>, Error> {
    let mut sketches = ctx.sketches.sketches().iter();
    let Some(owner) = sketches.find(|sketch| owns_entity(sketch.geometry(), entity)) else {
        return Ok(None);
    };
    let source = SketchToPlane::new(owner.geometry(), current_plane(ctx, owner)?, target);
    let shape = source.shape(entity).map_err(|e| Error(e.to_string()))?;
    Ok(shape.map(|shape| (owner.id(), shape)))
}

fn owns_entity(geometry: &Sketch2D, eid: SketchEntityId) -> bool {
    geometry.point(eid).is_ok()
        || geometry.line(eid).is_ok()
        || geometry.circle(eid).is_ok()
        || geometry.arc(eid).is_ok()
        || geometry.ellipse(eid).is_ok()
        || geometry.spline(eid).is_ok()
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
    [center, start, end]: [[f64; 2]; 3],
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
