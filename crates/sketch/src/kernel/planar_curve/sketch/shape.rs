// SPDX-License-Identifier: GPL-2.0-only
use super::super::{PlanarConicFrame, PlanarCurveDefinition, PlanarGeometry, construct};
use super::{ResolvedSketchCurve, SketchCurveFailure, SketchLineDomain};
use crate::sketch::{
    OwnedSketchGeometry, SketchArc2D, SketchCircle2D, SketchEllipse2D, SketchEntityId,
    SketchLine2D, SketchReadIndex,
};
use martensite_tkmath::{elclib, gp::Point2};
pub(super) mod endpoints;
pub(super) fn point(
    sketch: &SketchReadIndex<'_>,
    entity: SketchEntityId,
) -> Result<[f64; 2], SketchCurveFailure> {
    sketch
        .point(entity)
        .map(|point| point.position)
        .map_err(|cause| SketchCurveFailure::model(entity, cause))
}
/// Resolve a sketch entity into its native planar curve representation within `limit`.
pub fn resolve(
    sketch: &SketchReadIndex<'_>,
    entity: SketchEntityId,
    domain: SketchLineDomain,
    limit: f64,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    let geom = sketch
        .entity(entity)
        .map_err(|c| SketchCurveFailure::model(entity, c))?;
    resolve_geometry(sketch, entity, geom, domain, limit)
}

fn resolve_geometry(
    sketch: &SketchReadIndex<'_>,
    entity: SketchEntityId,
    geom: OwnedSketchGeometry<'_>,
    domain: SketchLineDomain,
    limit: f64,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    use OwnedSketchGeometry as G;
    match geom {
        G::Line(v) => line(sketch, v, domain, limit),
        G::Circle(v) => circle(sketch, v),
        G::Arc(v) => arc(sketch, v, limit),
        G::Ellipse(v) => ellipse(sketch, v),
        G::Spline(v) => super::spline::resolve(sketch, v, limit),
        G::OffsetSpline(v) => super::spline::offset(sketch, v, limit),
        G::EquationCurve(v) => super::spline::resolve_equation_curve(v),
        G::Point(_) => non_curve_error(entity, "point geometry: expected an analytic curve"),
        G::Text(_) => non_curve_error(entity, "text geometry: expected a single analytic curve"),
    }
}

fn non_curve_error(
    entity: SketchEntityId,
    msg: &str,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    Err(SketchCurveFailure::input(entity, msg.into()))
}

fn line(
    sketch: &SketchReadIndex<'_>,
    line: SketchLine2D,
    domain: SketchLineDomain,
    limit: f64,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    let ends = [
        point(sketch, line.endpoints[0])?,
        point(sketch, line.endpoints[1])?,
    ];
    let (geometry, length) = line_geometry(ends);
    let bounds = (domain == SketchLineDomain::Segment).then_some([0.0, length]);
    with_endpoint_residuals(
        resolved(line.id, geometry, bounds)?,
        [0.0, length],
        ends,
        limit,
    )
}

fn line_geometry(ends: [[f64; 2]; 2]) -> (PlanarGeometry, f64) {
    let direction = std::array::from_fn(|axis| ends[1][axis] - ends[0][axis]);
    let length = direction[0].hypot(direction[1]);
    (
        PlanarGeometry::Line {
            origin: ends[0],
            direction,
        },
        length,
    )
}
fn circle(
    sketch: &SketchReadIndex<'_>,
    circle: SketchCircle2D,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    let entity = circle.id;
    let frame = PlanarConicFrame {
        center: point(sketch, circle.center)?,
        axis: [1.0, 0.0],
        counterclockwise: true,
    };
    resolved(
        entity,
        PlanarGeometry::Circle {
            frame,
            radius: circle.radius,
        },
        None,
    )
}
fn ellipse(
    sketch: &SketchReadIndex<'_>,
    ellipse: SketchEllipse2D,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    let entity = ellipse.id();
    let frame = PlanarConicFrame {
        center: point(sketch, ellipse.center())?,
        axis: ellipse.major_axis(),
        counterclockwise: true,
    };
    resolved(
        entity,
        PlanarGeometry::Ellipse {
            frame,
            radii: ellipse.radii(),
        },
        None,
    )
}
fn arc(
    sketch: &SketchReadIndex<'_>,
    arc: SketchArc2D,
    limit: f64,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    let (frame, ends) = arc_frame(sketch, arc)?;
    let radius = sketch
        .arc_radius(arc.id)
        .map_err(|c| SketchCurveFailure::model(arc.id, c))?;
    let span = arc_span(arc.id, frame, radius, ends[1])?;
    let geom = PlanarGeometry::Circle { frame, radius };
    with_endpoint_residuals(
        resolved(arc.id, geom, Some([0.0, span]))?,
        [0.0, span],
        ends,
        limit,
    )
}

fn arc_frame(
    sketch: &SketchReadIndex<'_>,
    arc: SketchArc2D,
) -> Result<(PlanarConicFrame, [[f64; 2]; 2]), SketchCurveFailure> {
    let center = point(sketch, arc.center)?;
    let ends = [point(sketch, arc.start)?, point(sketch, arc.end)?];
    let axis = std::array::from_fn(|c| ends[0][c] - center[c]);
    let frame = PlanarConicFrame {
        center,
        axis,
        counterclockwise: arc.counter_clockwise,
    };
    Ok((frame, ends))
}

fn with_endpoint_residuals(
    mut result: ResolvedSketchCurve,
    params: [f64; 2],
    endpoints: [[f64; 2]; 2],
    limit: f64,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    result.endpoint_residuals = Some(endpoints::measure(&result, params, endpoints, limit)?);
    Ok(result)
}
fn arc_span(
    entity: SketchEntityId,
    frame: PlanarConicFrame,
    radius: f64,
    end: [f64; 2],
) -> Result<f64, SketchCurveFailure> {
    let circle = native_circle_2d(entity, frame, radius)?;
    let span = elclib::parameter(&circle, Point2::new(end[0], end[1]))
        .map_err(|c| SketchCurveFailure::curve(entity, c.into()))?;
    if !span.is_finite() || span <= 0.0 || span >= std::f64::consts::TAU {
        return Err(SketchCurveFailure::input(
            entity,
            format!(
                "arc span {span}: expected distinct endpoint directions with a positive sweep smaller than one turn"
            ),
        ));
    }
    Ok(span)
}
fn native_circle_2d(
    entity: SketchEntityId,
    frame: PlanarConicFrame,
    radius: f64,
) -> Result<martensite_tkmath::gp::Circle2, SketchCurveFailure> {
    construct::native_circle(frame, radius)
        .map_err(|c| SketchCurveFailure::curve(entity, c))?
        .circ2d()
        .map_err(|c| SketchCurveFailure::curve(entity, c.into()))
}
fn resolved(
    entity: SketchEntityId,
    geometry: PlanarGeometry,
    bounds: Option<[f64; 2]>,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    let definition = PlanarCurveDefinition {
        geometry,
        bounds,
        left_offset: 0.0,
    };
    construct::build_curve(&definition)
        .map_err(|cause| SketchCurveFailure::curve(entity, cause))?;
    Ok(ResolvedSketchCurve {
        entity,
        definition,
        endpoint_residuals: None,
        spline_construction: None,
    })
}
