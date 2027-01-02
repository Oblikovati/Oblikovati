// SPDX-License-Identifier: GPL-2.0-only
//! Display-only sampling of exact edges, using Martensite's curve discretizer.
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorCurve,
    topods::{self, Shape},
};
use martensite_tkg3d::adaptor3d::Adaptor3dCurve;
use martensite_tkgeombase::gcpnts::QuasiUniformDeflection;
use martensite_tkmath::geom_abs;
// Matches the established desktop sketch display point limit.
const MAXIMUM_CURVE_POINTS: u32 = 4096;

pub(crate) fn curve_parameters(
    shape: &Shape,
    range: [f64; 2],
    deflection: f64,
) -> Result<Vec<f64>, String> {
    validate_sample_range(range)?;
    if !deflection.is_finite() || deflection <= 0. {
        return Err(format!(
            "display deflection {deflection}: expected positive finite centimetres"
        ));
    }
    let edge = topods::edge(shape).map_err(|c| c.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|c| c.to_string())?;
    require_capacity(&curve, deflection)?;
    let mut parameters = sample_curve_parameters(&curve, range, deflection)?;
    canonicalize_sample_endpoints(&mut parameters, range)?;
    Ok(parameters)
}

fn sample_curve_parameters(
    curve: &BRepAdaptorCurve,
    [u0, u1]: [f64; 2],
    deflection: f64,
) -> Result<Vec<f64>, String> {
    let sampling = QuasiUniformDeflection::with_range(
        curve as &dyn Adaptor3dCurve,
        deflection,
        u0,
        u1,
        geom_abs::Shape::C1,
    )
    .map_err(|c| format!("drawing curve display sampling: {c}"))?;
    collect_sampling_parameters(&sampling)
}

fn collect_sampling_parameters(sampling: &QuasiUniformDeflection) -> Result<Vec<f64>, String> {
    let count = sampling.nb_points().map_err(|c| c.to_string())?;
    if !(2..=MAXIMUM_CURVE_POINTS as i32).contains(&count) {
        return Err(format!(
            "drawing curve sample count {count}: expected 2..={MAXIMUM_CURVE_POINTS}"
        ));
    }
    (1..=count)
        .map(|i| sampling.parameter(i).map_err(|c| c.to_string()))
        .collect()
}

fn canonicalize_sample_endpoints(parameters: &mut [f64], range: [f64; 2]) -> Result<(), String> {
    validate_sample_bounds(parameters, range)?;
    reconcile_endpoints(parameters, range)?;
    if parameters
        .windows(2)
        .any(|pair| !pair[0].is_finite() || !pair[1].is_finite() || pair[0] > pair[1])
    {
        return Err(format!(
            "sample parameters {parameters:?}: expected finite nondecreasing values in {range:?}"
        ));
    }
    Ok(())
}
fn validate_sample_bounds(parameters: &[f64], range: [f64; 2]) -> Result<(), String> {
    validate_sample_range(range)?;
    if parameters.len() < 2 {
        return Err(format!(
            "sample range {range:?}, count {}: expected at least two points",
            parameters.len()
        ));
    }
    Ok(())
}
fn validate_sample_range(range: [f64; 2]) -> Result<(), String> {
    if !range[0].is_finite() || !range[1].is_finite() || range[0] > range[1] {
        return Err(format!(
            "sample range {range:?}: expected ordered finite bounds"
        ));
    }
    Ok(())
}
fn reconcile_endpoints(parameters: &mut [f64], range: [f64; 2]) -> Result<(), String> {
    // Martensite #530: the circular sampler accumulates parameter roundoff at the end.
    let scale = range[0].abs().max(range[1].abs()).max(f64::MIN_POSITIVE);
    let bound = (scale * f64::EPSILON).max(f64::from_bits(1)) * parameters.len() as f64;
    let last = parameters.len() - 1;
    for (actual, expected) in [(parameters[0], range[0]), (parameters[last], range[1])] {
        if !actual.is_finite() || (actual - expected).abs() > bound {
            return Err(format!(
                "sample endpoint {actual}: expected {expected} within roundoff {bound}"
            ));
        }
    }
    parameters[0] = range[0];
    parameters[last] = range[1];
    Ok(())
}
fn require_capacity(curve: &BRepAdaptorCurve, deflection: f64) -> Result<(), String> {
    let radius = match curve.get_type().map_err(|cause| cause.to_string())? {
        geom_abs::CurveType::Circle => curve.circle().map_err(|cause| cause.to_string())?.radius(),
        geom_abs::CurveType::Ellipse => curve
            .ellipse()
            .map_err(|cause| cause.to_string())?
            .major_radius(),
        _ => return Ok(()),
    };
    oblikovati_sketch::SketchKernelService::require_round_sampling_capacity(
        radius,
        deflection,
        MAXIMUM_CURVE_POINTS,
    )
}

#[cfg(test)]
#[path = "discretize_tests.rs"]
mod tests;
