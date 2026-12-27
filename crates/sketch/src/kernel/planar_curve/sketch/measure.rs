// SPDX-License-Identifier: GPL-2.0-only
//! Measurements of authored sketch curves on the exact definitions; no display sample is read.
use super::{SketchCurveFailure, SketchLineDomain, shape};
use crate::kernel::planar_curve::{PlanarGeometry, construct};
use crate::sketch::{Sketch2D, SketchEntityId};
use martensite_tkg2d::{adaptor2d::Adaptor2dCurve2d, geom2d_adaptor::Geom2dAdaptorCurve};

use martensite_tkgeombase::gcpnts::AbscissaPoint;

/// What one curve measures by itself; example: `measure.length` for a selected line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchCurveMeasure {
    pub length: f64,
    pub endpoints: Option<[[f64; 2]; 2]>,
    pub conic: Option<SketchConicMeasure>,
}
/// Analytic conic properties, classified once with the public API's curve kinds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchConicMeasure {
    pub curve_type: oblikovati_api::types::Curve2dType,
    pub center: [f64; 2],
    pub radii: [f64; 2],
    /// Native parameter span, in radians; a full conic spans one turn.
    pub sweep: f64,
}

// tol:native extrema convergence, in working lengths
const ENDPOINT_LIMIT: f64 = 1e-6; // tol:weld authored endpoints against their analytic curve

/// Measure one curve; example: `measure_sketch_curve(&sketch, line)?.length`.
pub fn measure_sketch_curve(
    sketch: &Sketch2D,
    entity: SketchEntityId,
) -> Result<SketchCurveMeasure, SketchCurveFailure> {
    let resolved = resolve_sketch_curve(sketch, entity)?;
    let curve = construct::build_curve(&resolved).map_err(|cause| curve_failure(entity, cause))?;
    let adaptor = Geom2dAdaptorCurve::with_curve(&curve)
        .map_err(|cause| curve_failure(entity, cause.into()))?;
    // ADR-0035: fixed-order length has no error bound; use the kernel's metric resolution.
    let length =
        AbscissaPoint::length_with_tolerance(&adaptor, martensite_tkernel::precision::confusion())
            .map_err(|cause| curve_failure(entity, cause.into()))?;
    let ends = curve_ends(&adaptor);
    Ok(SketchCurveMeasure {
        length,
        // An unbounded basis has no authored ends, and a full circle's two ends are one point.
        endpoints: ends.filter(|_| resolved.bounds.is_some()),
        conic: conic_measure(&resolved.geometry, resolved.bounds),
    })
}
pub(super) fn curve_ends(curve: &Geom2dAdaptorCurve) -> Option<[[f64; 2]; 2]> {
    let [first, last] = parameter_span(curve)?;
    Some([position(curve, first)?, position(curve, last)?])
}
pub(super) fn parameter_span(curve: &Geom2dAdaptorCurve) -> Option<[f64; 2]> {
    Some([curve.first_parameter().ok()?, curve.last_parameter().ok()?])
}
fn conic_measure(
    geometry: &PlanarGeometry,
    bounds: Option<[f64; 2]>,
) -> Option<SketchConicMeasure> {
    let (center, radii, full, trimmed) = conic_parts(geometry)?;
    Some(SketchConicMeasure {
        curve_type: if bounds.is_some() { trimmed } else { full },
        center,
        radii,
        sweep: bounds.map_or(std::f64::consts::TAU, |[first, last]| last - first),
    })
}

type ConicParts = (
    [f64; 2],
    [f64; 2],
    oblikovati_api::types::Curve2dType,
    oblikovati_api::types::Curve2dType,
);

fn conic_parts(geometry: &PlanarGeometry) -> Option<ConicParts> {
    use oblikovati_api::types::{
        CIRCLE_CURVE2D, CIRCULAR_ARC_CURVE2D, ELLIPSE_FULL_CURVE2D, ELLIPTICAL_ARC_CURVE2D,
    };
    match geometry {
        PlanarGeometry::Circle { frame, radius } => Some((
            frame.center,
            [*radius; 2],
            CIRCLE_CURVE2D,
            CIRCULAR_ARC_CURVE2D,
        )),
        PlanarGeometry::Ellipse { frame, radii } => Some((
            frame.center,
            *radii,
            ELLIPSE_FULL_CURVE2D,
            ELLIPTICAL_ARC_CURVE2D,
        )),
        _ => None,
    }
}

/// The exact definition of one authored curve; example: for a kernel edge built from it.
pub fn resolve_sketch_curve(
    sketch: &Sketch2D,
    entity: SketchEntityId,
) -> Result<crate::kernel::planar_curve::PlanarCurveDefinition, SketchCurveFailure> {
    let index = sketch.read_index();
    shape::resolve(&index, entity, SketchLineDomain::Segment, ENDPOINT_LIMIT)
        .map(|resolved| resolved.definition)
}
/// The middle of a line or of a circular arc; `None` for each other curve, because the user cannot
/// see where its middle is.
///
/// # Example
/// `sketch_curve_middle(&sketch, line)?` of a line from (0, 0) to (2, 0) is `Some([1.0, 0.0])`.
pub fn sketch_curve_middle(
    sketch: &Sketch2D,
    entity: SketchEntityId,
) -> Result<Option<[f64; 2]>, SketchCurveFailure> {
    if sketch.line(entity).is_err() && sketch.arc(entity).is_err() {
        return Ok(None);
    }
    let resolved = resolve_sketch_curve(sketch, entity)?;
    let curve = construct::build_curve(&resolved).map_err(|cause| curve_failure(entity, cause))?;
    let adaptor = Geom2dAdaptorCurve::with_curve(&curve)
        .map_err(|cause| curve_failure(entity, cause.into()))?;
    let middle = parameter_span(&adaptor).map(|[first, last]| f64::midpoint(first, last));
    Ok(middle.and_then(|middle| position(&adaptor, middle)))
}
fn curve_failure(
    entity: SketchEntityId,
    cause: crate::kernel::planar_curve::PlanarCurveFailure,
) -> SketchCurveFailure {
    SketchCurveFailure::curve(entity, cause)
}
fn position(curve: &Geom2dAdaptorCurve, parameter: f64) -> Option<[f64; 2]> {
    let point = curve.value(parameter).ok()?;
    Some([point.x(), point.y()])
}

#[cfg(test)]
#[path = "measure_tests.rs"]
mod tests;
