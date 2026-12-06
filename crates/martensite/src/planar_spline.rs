// SPDX-License-Identifier: GPL-2.0-only
//! Strangler delegation to `oblikovati-sketch` for planar B-spline evaluation,
//! retaining `pub(crate)` kernel handle builders needed by legacy `planar_curve`.

use martensite_tkernel::{ncollection::Array1, standard::Handle};
use martensite_tkg2d::geom2d::{Geom2dBSplineCurve, Geom2dCurve, Geom2dOffsetCurve};
use martensite_tkmath::gp::Point2;
pub use oblikovati_sketch::{PlanarSplineDefinition, PlanarSplineSample};
use oblikovati_sketch::SketchKernelService;

pub(crate) mod validation {
    use super::PlanarSplineDefinition;

    pub(crate) fn require_definition(definition: &PlanarSplineDefinition) -> Result<(), String> {
        let counts = [
            definition.poles.len(),
            definition.knots.len(),
            definition.multiplicities.len(),
        ];
        let finite = definition
            .poles
            .iter()
            .flatten()
            .chain(&definition.knots)
            .all(|v| v.is_finite());
        let weights_ok = definition
            .weights
            .as_deref()
            .is_none_or(|w| w.iter().all(|v| v.is_finite()));
        if counts.iter().any(|c| *c > i32::MAX as usize) || !finite || !weights_ok {
            return Err(format!(
                "spline {definition:?}: expected finite poles/knots/weights within 32-bit bounds"
            ));
        }
        Ok(())
    }
}

/// Evaluate a parent or its signed left offset without sampled geometry.
pub fn evaluate_planar_spline(
    definition: &PlanarSplineDefinition,
    parameter: f64,
    left_offset: f64,
) -> Result<PlanarSplineSample, String> {
    SketchKernelService::evaluate_planar_spline(definition, parameter, left_offset)
}

pub(crate) fn build_parent(
    definition: &PlanarSplineDefinition,
) -> Result<Handle<dyn Geom2dCurve>, martensite_tkernel::standard::Failure> {
    let poles: Vec<Point2> = definition
        .poles
        .iter()
        .map(|p| Point2::new(p[0], p[1]))
        .collect();
    let poles = Array1::from_shared(&poles, 1);
    let knots = Array1::from_shared(&definition.knots, 1);
    let mults = Array1::from_shared(&definition.multiplicities, 1);
    let curve = match &definition.weights {
        None => Geom2dBSplineCurve::new(
            &poles,
            &knots,
            &mults,
            definition.degree,
            definition.periodic,
        ),
        Some(weights) => Geom2dBSplineCurve::with_weights(
            &poles,
            &Array1::from_shared(weights, 1),
            &knots,
            &mults,
            definition.degree,
            definition.periodic,
        ),
    };
    curve.map(|c| Handle::new(c).cast())
}

pub(crate) fn build_left_offset(
    parent: &Handle<dyn Geom2dCurve>,
    left_offset: f64,
) -> Result<Geom2dOffsetCurve, martensite_tkernel::standard::Failure> {
    Geom2dOffsetCurve::new(parent, -left_offset, false)
}
