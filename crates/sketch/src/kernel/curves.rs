// SPDX-License-Identifier: GPL-2.0-only
//! Direct Martensite 2D curve evaluation and closest-point picking for `Sketch2D`.

use crate::{
    error::SketchError,
    sketch2d::{Sketch2D, SketchEntity},
};
use martensite_tkernel::{precision, standard::Handle};
use martensite_tkg2d::{
    geom2d::{Geom2dCircle, Geom2dCurve, Geom2dEllipse, Geom2dLine, Geom2dTrimmedCurve},
    geom2d_adaptor::Geom2dAdaptorCurve,
};
use martensite_tkgeomalgo::geom2d_api::ExtremaCurveCurve;
use martensite_tkgeombase::{extrema::ExtPC2d, gcpnts::AbscissaPoint};
use martensite_tkmath::gp::{Axis2d, Direction2, Ellipse2, Point2};

/// Evaluated analytic curve summary derived from Martensite without exposing kernel handles.
#[derive(Clone, Debug, PartialEq)]
pub struct SolvedSketchCurve {
    pub entity_id: u64,
    pub length: f64,
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub closed: bool,
}

/// Closest-entity pick witness returned by Martensite curve extrema queries.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchPickWitness {
    pub entity_id: u64,
    pub distance: f64,
    pub closest_point: [f64; 2],
}

pub(super) fn build_curves(sketch: &Sketch2D) -> Result<Vec<SolvedSketchCurve>, SketchError> {
    let mut solved = Vec::new();
    for entity in sketch.entities() {
        if !entity.is_construction()
            && let Some(handle) = entity_curve_handle(sketch, entity)?
        {
            solved.push(measure_curve(entity.id(), &handle, is_closed(entity))?);
        }
    }
    Ok(solved)
}

pub(super) fn hit_test_pick(
    sketch: &Sketch2D,
    point: [f64; 2],
    max_distance: f64,
) -> Result<Option<SketchPickWitness>, SketchError> {
    let query = Point2::new(point[0], point[1]);
    let mut best: Option<SketchPickWitness> = None;
    for entity in sketch.entities() {
        if let Some(handle) = entity_curve_handle(sketch, entity)?
            && let Some(hit) = closest_on_curve(entity.id(), &handle, query, max_distance)?
            && best.as_ref().is_none_or(|cur| hit.distance < cur.distance)
        {
            best = Some(hit);
        }
    }
    Ok(best)
}

pub(super) fn curve_separation(
    sketch: &Sketch2D,
    first_id: u64,
    second_id: u64,
) -> Result<f64, SketchError> {
    let first = lookup_curve_handle(sketch, first_id)?;
    let second = lookup_curve_handle(sketch, second_id)?;
    let (u0, u1) = curve_bounds(&first)?;
    let (v0, v1) = curve_bounds(&second)?;
    let extrema = ExtremaCurveCurve::new(&first, &second, u0, u1, v0, v1)
        .map_err(|err| kernel_err("curve extrema", err))?;
    if extrema.nb_extrema() == 0 {
        return Err(SketchError::Kernel("curve separation: no extrema".into()));
    }
    extrema
        .lower_distance()
        .map_err(|err| kernel_err("curve separation distance", err))
}

fn curve_bounds(handle: &Handle<dyn Geom2dCurve>) -> Result<(f64, f64), SketchError> {
    let c = handle
        .get()
        .ok_or_else(|| SketchError::Kernel("missing curve handle".into()))?;
    Ok((c.first_parameter(), c.last_parameter()))
}

fn lookup_curve_handle(
    sketch: &Sketch2D,
    entity_id: u64,
) -> Result<Handle<dyn Geom2dCurve>, SketchError> {
    let entity = sketch
        .entities()
        .iter()
        .find(|e| e.id() == entity_id)
        .ok_or_else(|| SketchError::InvalidReference(format!("unknown entity {entity_id}")))?;
    entity_curve_handle(sketch, entity)?
        .ok_or_else(|| SketchError::Definition(format!("entity {entity_id} is not a 2D curve")))
}

fn entity_curve_handle(
    sketch: &Sketch2D,
    entity: &SketchEntity,
) -> Result<Option<Handle<dyn Geom2dCurve>>, SketchError> {
    match entity {
        SketchEntity::Line { start, end, .. } => Ok(Some(line_handle(sketch, *start, *end)?)),
        SketchEntity::Circle { center, radius, .. } => {
            Ok(Some(circle_handle(sketch, *center, *radius)?))
        }
        SketchEntity::Ellipse { .. } => ellipse_entity_handle(sketch, entity),
        _ => Ok(None),
    }
}

fn ellipse_entity_handle(
    sketch: &Sketch2D,
    entity: &SketchEntity,
) -> Result<Option<Handle<dyn Geom2dCurve>>, SketchError> {
    if let SketchEntity::Ellipse {
        center: c,
        major_radius: maj,
        minor_radius: min,
        rotation_radians: rot,
        ..
    } = *entity
    {
        return Ok(Some(ellipse_handle(sketch, c, [maj, min], rot)?));
    }
    Ok(None)
}

fn line_handle(
    sketch: &Sketch2D,
    start: u64,
    end: u64,
) -> Result<Handle<dyn Geom2dCurve>, SketchError> {
    let a = require_point(sketch, start)?;
    let b = require_point(sketch, end)?;
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let dir = Direction2::new(dx, dy).map_err(|err| kernel_err("line direction", err))?;
    let base: Handle<dyn Geom2dCurve> =
        Handle::new(Geom2dLine::from_point(Point2::new(a[0], a[1]), dir)).cast();
    let trimmed = Geom2dTrimmedCurve::new(&base, 0.0, dx.hypot(dy), true, true)
        .map_err(|err| kernel_err("trimmed line", err))?;
    Ok(Handle::new(trimmed).cast())
}

fn circle_handle(
    sketch: &Sketch2D,
    center: u64,
    radius: f64,
) -> Result<Handle<dyn Geom2dCurve>, SketchError> {
    let c = require_point(sketch, center)?;
    let axis = Axis2d::new(Point2::new(c[0], c[1]), Direction2::new(1.0, 0.0).unwrap());
    let circle =
        Geom2dCircle::from_axis(axis, radius, true).map_err(|err| kernel_err("circle", err))?;
    Ok(Handle::new(circle).cast())
}

fn ellipse_handle(
    sketch: &Sketch2D,
    center: u64,
    radii: [f64; 2],
    rotation: f64,
) -> Result<Handle<dyn Geom2dCurve>, SketchError> {
    let c = require_point(sketch, center)?;
    let dir = Direction2::new(rotation.cos(), rotation.sin())
        .map_err(|err| kernel_err("ellipse axis", err))?;
    let axis = Axis2d::new(Point2::new(c[0], c[1]), dir);
    let (maj, min) = (radii[0].max(radii[1]), radii[0].min(radii[1]));
    let conic =
        Ellipse2::from_x_axis(axis, maj, min, true).map_err(|err| kernel_err("ellipse", err))?;
    Ok(Handle::new(Geom2dEllipse::from_elips2d(conic)).cast())
}

fn measure_curve(
    entity_id: u64,
    handle: &Handle<dyn Geom2dCurve>,
    closed: bool,
) -> Result<SolvedSketchCurve, SketchError> {
    let adaptor =
        Geom2dAdaptorCurve::with_curve(handle).map_err(|err| kernel_err("curve adaptor", err))?;
    let length = AbscissaPoint::length_with_tolerance(&adaptor, precision::confusion())
        .map_err(|err| kernel_err("curve length", err))?;
    let (start, end) = curve_endpoints(handle)?;
    Ok(SolvedSketchCurve {
        entity_id,
        length,
        start,
        end,
        closed,
    })
}

fn curve_endpoints(handle: &Handle<dyn Geom2dCurve>) -> Result<([f64; 2], [f64; 2]), SketchError> {
    let curve = handle
        .get()
        .ok_or_else(|| SketchError::Kernel("missing curve handle".into()))?;
    let p0 = curve
        .value(curve.first_parameter())
        .map_err(|err| kernel_err("curve start", err))?;
    let p1 = curve
        .value(curve.last_parameter())
        .map_err(|err| kernel_err("curve end", err))?;
    Ok(([p0.x(), p0.y()], [p1.x(), p1.y()]))
}

fn closest_on_curve(
    entity_id: u64,
    handle: &Handle<dyn Geom2dCurve>,
    query: Point2,
    max_distance: f64,
) -> Result<Option<SketchPickWitness>, SketchError> {
    let adaptor =
        Geom2dAdaptorCurve::with_curve(handle).map_err(|err| kernel_err("pick adaptor", err))?;
    let (u0, u1) = curve_bounds(handle)?;
    let extrema = ExtPC2d::with_range(query, &adaptor, u0, u1, precision::confusion())
        .map_err(|err| kernel_err("pick extrema", err))?;
    best_extrema_hit(entity_id, &extrema, max_distance)
}

fn best_extrema_hit(
    entity_id: u64,
    extrema: &ExtPC2d<'_>,
    max_distance: f64,
) -> Result<Option<SketchPickWitness>, SketchError> {
    let count = extrema
        .nb_ext()
        .map_err(|err| kernel_err("pick count", err))?;
    let mut best: Option<SketchPickWitness> = None;
    for index in 1..=count {
        let dist = extrema
            .square_distance(index)
            .map_err(|err| kernel_err("pick sqdist", err))?
            .sqrt();
        if dist <= max_distance && best.as_ref().is_none_or(|cur| dist < cur.distance) {
            best = Some(witness_at(entity_id, extrema, index, dist)?);
        }
    }
    Ok(best)
}

fn witness_at(
    entity_id: u64,
    extrema: &ExtPC2d<'_>,
    index: i32,
    distance: f64,
) -> Result<SketchPickWitness, SketchError> {
    let on_curve = extrema
        .point(index)
        .map_err(|err| kernel_err("pick point", err))?;
    let pt = on_curve.value();
    Ok(SketchPickWitness {
        entity_id,
        distance,
        closest_point: [pt.x(), pt.y()],
    })
}

fn require_point(sketch: &Sketch2D, point_id: u64) -> Result<[f64; 2], SketchError> {
    sketch
        .point_position(point_id)
        .ok_or_else(|| SketchError::InvalidReference(format!("unknown sketch point {point_id}")))
}

fn is_closed(entity: &SketchEntity) -> bool {
    matches!(
        entity,
        SketchEntity::Circle { .. } | SketchEntity::Ellipse { .. }
    )
}

fn kernel_err(label: &str, err: impl std::fmt::Display) -> SketchError {
    SketchError::Kernel(format!("{label}: {err}"))
}
