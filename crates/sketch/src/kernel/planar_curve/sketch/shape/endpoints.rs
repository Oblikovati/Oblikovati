// SPDX-License-Identifier: GPL-2.0-only
use super::{ResolvedSketchCurve, SketchCurveFailure, construct};
pub(in crate::kernel::planar_curve::sketch) fn measure(
    curve: &ResolvedSketchCurve,
    parameters: [f64; 2],
    endpoints: [[f64; 2]; 2],
    limit: f64,
) -> Result<[f64; 2], SketchCurveFailure> {
    let native = construct::build_curve(&curve.definition)
        .map_err(|cause| SketchCurveFailure::curve(curve.entity, cause))?;
    Ok([
        endpoint_residual(curve.entity, &native, 0, parameters[0], endpoints[0], limit)?,
        endpoint_residual(curve.entity, &native, 1, parameters[1], endpoints[1], limit)?,
    ])
}

fn endpoint_residual(
    entity: crate::sketch::SketchEntityId,
    native: &construct::CurveHandle,
    index: usize,
    parameter: f64,
    endpoint: [f64; 2],
    limit: f64,
) -> Result<f64, SketchCurveFailure> {
    let actual = native
        .value(parameter)
        .map_err(|cause| SketchCurveFailure::curve(entity, cause.into()))?;
    let residual = (actual.x() - endpoint[0]).hypot(actual.y() - endpoint[1]);
    if residual.is_finite() && residual <= limit {
        return Ok(residual);
    }
    Err(endpoint_residual_error(
        entity, index, endpoint, residual, limit,
    ))
}

fn endpoint_residual_error(
    entity: crate::sketch::SketchEntityId,
    index: usize,
    endpoint: [f64; 2],
    residual: f64,
    limit: f64,
) -> SketchCurveFailure {
    SketchCurveFailure::input(
        entity,
        format!(
            "endpoint {index} = {endpoint:?}, residual {residual}: expected distance <= {limit} to the authored analytic curve"
        ),
    )
}
