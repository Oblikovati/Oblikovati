// SPDX-License-Identifier: GPL-2.0-only
use crate::sketch::SketchSplineKind;
use martensite_tkg2d::geom2d::Geom2dCurve;
use martensite_tkgeomalgo::sketch_spline::{
    SketchFitSpacing, SketchSplineIntent, SketchSplineOptionsV1, build_unhandled_spline,
};
use martensite_tkmath::gp::Point2;
use oblikovati_api::types::{SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET};

/// Return the native unhandled fit derivative at an authored point.
/// Example: `natural_fit_tangent(&points, false, 0, kind)?` before adding a handle.
pub fn natural_fit_tangent(
    points: &[[f64; 2]],
    closed: bool,
    fit_index: usize,
    kind: SketchSplineKind,
) -> Result<[f64; 2], String> {
    if fit_index >= points.len() {
        return Err(format!(
            "fit point index {fit_index}: expected an index below {}",
            points.len()
        ));
    }
    let spacing = fit_spacing(kind)
        .ok_or_else(|| format!("spline kind {kind:?}: expected a supported fit spline"))?;
    let native: Vec<_> = points.iter().map(|p| Point2::new(p[0], p[1])).collect();
    eval_fit_derivative(&native, spacing, closed, fit_index)
}

fn eval_fit_derivative(
    native: &[Point2],
    spacing: SketchFitSpacing,
    closed: bool,
    fit_index: usize,
) -> Result<[f64; 2], String> {
    let report = build_unhandled_spline(
        native,
        SketchSplineIntent::Fit(spacing),
        closed,
        SketchSplineOptionsV1::default(),
    )
    .map_err(|cause| cause.to_string())?;
    let curve = report.definition.curve().map_err(|e| e.to_string())?;
    let d1 = curve
        .eval_d1(report.stations[fit_index])
        .map_err(|e| e.to_string())?
        .d1;
    Ok([d1.x(), d1.y()])
}

pub(super) fn fit_spacing(kind: SketchSplineKind) -> Option<SketchFitSpacing> {
    match kind {
        SketchSplineKind::Fit {
            method: SPLINE_FIT_SMOOTH,
        } => Some(SketchFitSpacing::Centripetal),
        SketchSplineKind::Fit {
            method: SPLINE_FIT_CHORD,
        } => Some(SketchFitSpacing::ChordLength),
        SketchSplineKind::Fit {
            method: SPLINE_FIT_SWEET,
        } => Some(SketchFitSpacing::Uniform),
        _ => None,
    }
}

#[cfg(test)]
#[path = "natural_tangent_tests.rs"]
mod tests;
