// SPDX-License-Identifier: GPL-2.0-only
//! Entity creation helpers for 2D Sketch Project Geometry.
use super::super::RecipeReservations;
use crate::{
    document_sketch::{DocumentSketchId, SketchGeometryProjection, SketchProjectionSource},
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchPoint2D,
        SketchSpline2D,
    },
};

pub(super) fn project_source_entity(
    src: &Sketch2D,
    entity: SketchEntityId,
    dst: &mut Sketch2D,
    target: DocumentSketchId,
    map_pt: &dyn Fn([f64; 2]) -> Result<[f64; 2], String>,
    source: SketchProjectionSource,
    ids: &mut RecipeReservations<'_>,
) -> Result<Option<SketchGeometryProjection>, String> {
    if let Ok(line) = src.line(entity) {
        let a = map_pt(
            src.point(line.endpoints[0])
                .map_err(|e| e.to_string())?
                .position,
        )?;
        let b = map_pt(
            src.point(line.endpoints[1])
                .map_err(|e| e.to_string())?
                .position,
        )?;
        return Ok(Some(create_projected_line(dst, target, a, b, source, ids)?));
    }
    if let Ok(circle) = src.circle(entity) {
        let center = map_pt(
            src.point(circle.center)
                .map_err(|e| e.to_string())?
                .position,
        )?;
        return Ok(Some(create_projected_circle(
            dst,
            target,
            center,
            circle.radius,
            source,
            ids,
        )?));
    }
    if let Ok(arc) = src.arc(entity) {
        let c = map_pt(src.point(arc.center).map_err(|e| e.to_string())?.position)?;
        let a = map_pt(src.point(arc.start).map_err(|e| e.to_string())?.position)?;
        let b = map_pt(src.point(arc.end).map_err(|e| e.to_string())?.position)?;
        return Ok(Some(create_projected_arc(
            dst,
            target,
            c,
            a,
            b,
            arc.counter_clockwise,
            source,
            ids,
        )?));
    }
    if let Ok(spline) = src.spline(entity) {
        let mut anchored = Vec::with_capacity(spline.points().len());
        let mut point_ids = Vec::with_capacity(spline.points().len());
        for &pid in spline.points() {
            let pos = map_pt(src.point(pid).map_err(|e| e.to_string())?.position)?;
            let new_pid = alloc_entity(ids)?;
            dst.add_defining_point(new_pid, pos)
                .map_err(|e| e.to_string())?;
            point_ids.push(new_pid);
            anchored.push((new_pid, pos));
        }
        let id = alloc_entity(ids)?;
        let copy = SketchSpline2D::new(id, point_ids.clone(), spline.closed(), spline.kind())
            .map_err(|e| e.to_string())?;
        dst.add_spline(copy).map_err(|e| e.to_string())?;
        let cid = ground_points(dst, target, &anchored, ids)?;
        return Ok(Some(SketchGeometryProjection {
            entity: id,
            points: point_ids,
            ground_constraint: Some(cid),
            source,
        }));
    }
    if let Ok(pt) = src.point(entity) {
        let pos = map_pt(pt.position)?;
        return Ok(Some(create_projected_point(dst, target, pos, source, ids)?));
    }
    Ok(None)
}

pub(super) fn create_projected_line(
    dst: &mut Sketch2D,
    target: DocumentSketchId,
    a: [f64; 2],
    b: [f64; 2],
    source: SketchProjectionSource,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchGeometryProjection, String> {
    let p0 = alloc_entity(ids)?;
    let p1 = alloc_entity(ids)?;
    let line_id = alloc_entity(ids)?;
    dst.add_defining_point(p0, a).map_err(|e| e.to_string())?;
    dst.add_defining_point(p1, b).map_err(|e| e.to_string())?;
    dst.add_line(line_id, [p0, p1]).map_err(|e| e.to_string())?;
    let cid = ground_points(dst, target, &[(p0, a), (p1, b)], ids)?;
    Ok(SketchGeometryProjection {
        entity: line_id,
        points: vec![p0, p1],
        ground_constraint: Some(cid),
        source,
    })
}

pub(super) fn create_projected_circle(
    dst: &mut Sketch2D,
    target: DocumentSketchId,
    center: [f64; 2],
    radius: f64,
    source: SketchProjectionSource,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchGeometryProjection, String> {
    let c = alloc_entity(ids)?;
    let id = alloc_entity(ids)?;
    dst.add_defining_point(c, center)
        .map_err(|e| e.to_string())?;
    dst.add_circle(id, c, radius).map_err(|e| e.to_string())?;
    let cid = ids
        .allocate_sketch_constraint(target)
        .map_err(|e| e.to_string())?;
    dst.add_constraint(
        cid,
        PlanarConstraint::FixCircle {
            circle: id,
            center,
            radius,
        },
    )
    .map_err(|e| e.to_string())?;
    Ok(SketchGeometryProjection {
        entity: id,
        points: vec![c],
        ground_constraint: Some(cid),
        source,
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn create_projected_arc(
    dst: &mut Sketch2D,
    target: DocumentSketchId,
    center: [f64; 2],
    start: [f64; 2],
    end: [f64; 2],
    ccw: bool,
    source: SketchProjectionSource,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchGeometryProjection, String> {
    let c = alloc_entity(ids)?;
    let a = alloc_entity(ids)?;
    let b = alloc_entity(ids)?;
    let id = alloc_entity(ids)?;
    for (pid, pos) in [(c, center), (a, start), (b, end)] {
        dst.add_defining_point(pid, pos)
            .map_err(|e| e.to_string())?;
    }
    dst.add_arc(id, c, [a, b], ccw).map_err(|e| e.to_string())?;
    let cid = ground_points(dst, target, &[(c, center), (a, start), (b, end)], ids)?;
    Ok(SketchGeometryProjection {
        entity: id,
        points: vec![c, a, b],
        ground_constraint: Some(cid),
        source,
    })
}

pub(super) fn create_projected_point(
    dst: &mut Sketch2D,
    target: DocumentSketchId,
    pos: [f64; 2],
    source: SketchProjectionSource,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchGeometryProjection, String> {
    let pid = alloc_entity(ids)?;
    dst.add_point(pid, pos).map_err(|e| e.to_string())?;
    let cid = ground_points(dst, target, &[(pid, pos)], ids)?;
    Ok(SketchGeometryProjection {
        entity: pid,
        points: vec![pid],
        ground_constraint: Some(cid),
        source,
    })
}

fn alloc_entity(ids: &mut RecipeReservations<'_>) -> Result<SketchEntityId, String> {
    ids.allocate_sketch_entity().map_err(|e| e.to_string())
}

fn ground_points(
    dst: &mut Sketch2D,
    target: DocumentSketchId,
    points: &[(SketchEntityId, [f64; 2])],
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchConstraintId, String> {
    let cid = ids
        .allocate_sketch_constraint(target)
        .map_err(|e| e.to_string())?;
    let anchors = points
        .iter()
        .map(|&(id, position)| SketchPoint2D { id, position })
        .collect();
    dst.add_constraint(cid, PlanarConstraint::Ground { points: anchors })
        .map_err(|e| e.to_string())?;
    Ok(cid)
}
