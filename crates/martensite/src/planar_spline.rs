// SPDX-License-Identifier: GPL-2.0-only
//! Strangler delegation to `oblikovati-sketch` for planar B-spline evaluation.

pub use oblikovati_sketch::{PlanarSplineDefinition, PlanarSplineSample};
use oblikovati_sketch::SketchKernelService;

/// Evaluate a parent or its signed left offset without sampled geometry.
pub fn evaluate_planar_spline(
    definition: &PlanarSplineDefinition,
    parameter: f64,
    left_offset: f64,
) -> Result<PlanarSplineSample, String> {
    SketchKernelService::evaluate_planar_spline(definition, parameter, left_offset)
}
