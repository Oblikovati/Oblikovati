// SPDX-License-Identifier: GPL-2.0-only
//! The smallest distance between two sketch curves, on their exact definitions.
use super::{SketchCurveFailure, nearest_sketch_entity_candidate, resolve_sketch_curve};
use crate::kernel::planar_curve::{PlanarPickOptionsV1, construct};
use crate::sketch::{Sketch2D, SketchEntityId};
use martensite_tkg2d::geom2d_adaptor::Geom2dAdaptorCurve;
use martensite_tkgeomalgo::geom2d_api::ExtremaCurveCurve;

/// A place on each of the two measured items.
pub type NearestPlaces = [[f64; 2]; 2];

/// The places where two curves are nearest to each other. Curves that are parallel all along have
/// many such places; the result is then one at an end of a curve.
///
/// # Example
/// `nearest_places(&sketch, [line, circle])?`
pub fn nearest_places(
    sketch: &Sketch2D,
    curves: [SketchEntityId; 2],
) -> Result<NearestPlaces, SketchCurveFailure> {
    let mut found = interior_places(sketch, curves)?;
    found.extend(end_places(sketch, curves)?);
    let [first, second] = curves;
    let flipped = end_places(sketch, [second, first])?;
    found.extend(flipped.into_iter().map(|[a, b]| [b, a]));
    let nearest = found.into_iter().min_by(|a, b| gap(a).total_cmp(&gap(b)));
    nearest.ok_or_else(|| {
        let expected = format!("curves {curves:?}: expected a finite distance");
        SketchCurveFailure::input(first, expected)
    })
}

fn gap([a, b]: &NearestPlaces) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Each end of the first curve with the place on the second one that is nearest to it.
fn end_places(
    sketch: &Sketch2D,
    [from, onto]: [SketchEntityId; 2],
) -> Result<Vec<NearestPlaces>, SketchCurveFailure> {
    let (curve, _) = native(sketch, from)?;
    let ends = super::measure::curve_ends(&curve).unwrap_or_default();
    let nearest = |end| {
        let options = PlanarPickOptionsV1::default();
        let near = nearest_sketch_entity_candidate(sketch, onto, end, options)?;
        Ok([end, near.position])
    };
    ends.into_iter().map(nearest).collect()
}

/// The places between the ends where the distance has an extreme, and the intersections.
fn interior_places(
    sketch: &Sketch2D,
    curves: [SketchEntityId; 2],
) -> Result<Vec<NearestPlaces>, SketchCurveFailure> {
    let [first, second] = curves.map(|curve| native(sketch, curve));
    let ((a, a_handle), (b, b_handle)) = (first?, second?);
    let (Some(a), Some(b)) = (
        super::measure::parameter_span(&a),
        super::measure::parameter_span(&b),
    ) else {
        return Ok(Vec::new());
    };
    let extrema = ExtremaCurveCurve::new(&a_handle, &b_handle, a[0], a[1], b[0], b[1])
        .map_err(|cause| SketchCurveFailure::curve(curves[0], cause.into()))?;
    collect_extrema_places(curves[0], &extrema)
}

fn collect_extrema_places(
    entity: SketchEntityId,
    extrema: &ExtremaCurveCurve,
) -> Result<Vec<NearestPlaces>, SketchCurveFailure> {
    (1..=extrema.nb_extrema())
        .map(|index| {
            let (a, b) = extrema
                .points(index)
                .map_err(|cause| SketchCurveFailure::curve(entity, cause.into()))?;
            Ok([[a.x(), a.y()], [b.x(), b.y()]])
        })
        .collect()
}

type NativeCurve = (Geom2dAdaptorCurve, construct::CurveHandle);

fn native(sketch: &Sketch2D, entity: SketchEntityId) -> Result<NativeCurve, SketchCurveFailure> {
    let failed = |cause| SketchCurveFailure::curve(entity, cause);
    let definition = resolve_sketch_curve(sketch, entity)?;
    let handle = construct::build_curve(&definition).map_err(failed)?;
    let curve = Geom2dAdaptorCurve::with_curve(&handle).map_err(|cause| failed(cause.into()))?;
    Ok((curve, handle))
}

#[cfg(test)]
#[path = "measure_distance_tests.rs"]
mod tests;
