// SPDX-License-Identifier: GPL-2.0-only
//! Deviation combs for curve-to-curve, curve-to-surface, and surface-to-surface
//! tolerance verification (Milestone M49 P3, #4256).

pub use super::closest_point::{closest_point_on_curve, closest_point_on_surface};

use super::closest_point::{
    build_curve_seed_table, build_surface_seed_table, closest_point_on_curve_with_table,
    closest_point_on_surface_with_table,
};
use super::{LocatorError, validate_finite_point};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use serde::{Deserialize, Serialize};

/// A single deviation comb needle from a sampled source point to its closest target point.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviationNeedle {
    pub source_point: [f64; 3],
    pub target_point: [f64; 3],
    pub distance: f64,
    pub out_of_tolerance: bool,
}

/// Aggregated deviation comb report with per-sample needles and min/max/RMS statistics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviationReport {
    pub needles: Vec<DeviationNeedle>,
    pub min_distance: f64,
    pub max_distance: f64,
    pub rms_distance: f64,
    pub max_point: [f64; 3],
    pub out_of_tolerance_count: usize,
}

/// Measure curve-to-curve deviation by sampling `curve_a` at `samples` stations and projecting
/// each point onto `curve_b` using Newton-Raphson closest-point refinement.
///
/// Example:
/// ```ignore
/// let report = measure_curve_to_curve_deviation(&curve_a, &curve_b, 25, 0.05)?;
/// ```ignore
pub fn measure_curve_to_curve_deviation(
    curve_a: &NurbsCurve3D,
    curve_b: &NurbsCurve3D,
    samples: usize,
    tolerance: f64,
) -> Result<DeviationReport, LocatorError> {
    validate_sample_count(samples, "samples")?;
    validate_tolerance(tolerance)?;

    let (t0, t1) = curve_a.domain();
    let table = build_curve_seed_table(curve_b);
    let mut needles = Vec::with_capacity(samples);
    let mut prev_t: Option<f64> = None;

    for i in 0..samples {
        let alpha = i as f64 / (samples - 1) as f64;
        let ta = t0 + alpha * (t1 - t0);
        let source_point = curve_a.eval(ta);
        validate_finite_point(source_point, "curve_a sample")?;
        let (tb, target_point, distance) =
            closest_point_on_curve_with_table(curve_b, source_point, prev_t, &table);
        prev_t = Some(tb);
        needles.push(DeviationNeedle {
            source_point,
            target_point,
            distance,
            out_of_tolerance: distance > tolerance,
        });
    }

    Ok(summarize_needles(needles))
}

/// Measure curve-to-surface deviation by sampling `curve` at `samples` stations and projecting
/// each point onto `patch` using Newton-Raphson closest-point refinement.
///
/// Example:
/// ```ignore
/// let report = measure_curve_to_surface_deviation(&curve, &patch, 25, 0.05)?;
/// ```ignore
pub fn measure_curve_to_surface_deviation(
    curve: &NurbsCurve3D,
    patch: &NurbsSurfacePatch,
    samples: usize,
    tolerance: f64,
) -> Result<DeviationReport, LocatorError> {
    validate_sample_count(samples, "samples")?;
    validate_tolerance(tolerance)?;

    let (t0, t1) = curve.domain();
    let table = build_surface_seed_table(patch);
    let mut needles = Vec::with_capacity(samples);
    let mut prev_uv: Option<[f64; 2]> = None;

    for i in 0..samples {
        let alpha = i as f64 / (samples - 1) as f64;
        let t = t0 + alpha * (t1 - t0);
        let source_point = curve.eval(t);
        validate_finite_point(source_point, "curve sample")?;
        let (uv, target_point, distance) =
            closest_point_on_surface_with_table(patch, source_point, prev_uv, &table);
        prev_uv = Some(uv);
        needles.push(DeviationNeedle {
            source_point,
            target_point,
            distance,
            out_of_tolerance: distance > tolerance,
        });
    }

    Ok(summarize_needles(needles))
}

/// Measure surface-to-surface deviation by sampling `patch_a` on a `nu x nv` grid and projecting
/// each point onto `patch_b` using Newton-Raphson closest-point refinement.
///
/// Example:
/// ```ignore
/// let report = measure_surface_to_surface_deviation(&patch_a, &patch_b, 9, 9, 0.05)?;
/// ```ignore
pub fn measure_surface_to_surface_deviation(
    patch_a: &NurbsSurfacePatch,
    patch_b: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
    tolerance: f64,
) -> Result<DeviationReport, LocatorError> {
    validate_sample_count(nu, "nu")?;
    validate_sample_count(nv, "nv")?;
    validate_tolerance(tolerance)?;

    let (u0, u1) = patch_a.u_domain();
    let (v0, v1) = patch_a.v_domain();
    let table = build_surface_seed_table(patch_b);
    let mut needles = Vec::with_capacity(nu * nv);

    for iu in 0..nu {
        let u = u0 + (iu as f64 / (nu - 1) as f64) * (u1 - u0);
        let mut prev_uv: Option<[f64; 2]> = None;
        for iv in 0..nv {
            let v = v0 + (iv as f64 / (nv - 1) as f64) * (v1 - v0);
            let source_point = patch_a.eval(u, v);
            validate_finite_point(source_point, "patch_a sample")?;
            let (uv, target_point, distance) =
                closest_point_on_surface_with_table(patch_b, source_point, prev_uv, &table);
            prev_uv = Some(uv);
            needles.push(DeviationNeedle {
                source_point,
                target_point,
                distance,
                out_of_tolerance: distance > tolerance,
            });
        }
    }

    Ok(summarize_needles(needles))
}

fn validate_sample_count(count: usize, label: &str) -> Result<(), LocatorError> {
    if count < 2 {
        return Err(LocatorError::InvalidInput(format!(
            "{label} must be at least 2, got {count}"
        )));
    }
    Ok(())
}

fn validate_tolerance(tolerance: f64) -> Result<(), LocatorError> {
    if !tolerance.is_finite() || tolerance < 0.0 {
        return Err(LocatorError::InvalidInput(format!(
            "tolerance must be finite and >= 0, got {tolerance}"
        )));
    }
    Ok(())
}

fn summarize_needles(needles: Vec<DeviationNeedle>) -> DeviationReport {
    let mut min_distance = f64::INFINITY;
    let mut max_distance = -1.0_f64;
    let mut max_point = [0.0; 3];
    let mut sum_sq = 0.0_f64;
    let mut out_of_tolerance_count = 0usize;

    for needle in &needles {
        let d = needle.distance;
        if d < min_distance {
            min_distance = d;
        }
        if d > max_distance {
            max_distance = d;
            max_point = needle.source_point;
        }
        sum_sq += d * d;
        if needle.out_of_tolerance {
            out_of_tolerance_count += 1;
        }
    }

    let rms_distance = if needles.is_empty() {
        0.0
    } else {
        (sum_sq / needles.len() as f64).sqrt()
    };

    DeviationReport {
        needles,
        min_distance: if min_distance.is_finite() {
            min_distance
        } else {
            0.0
        },
        max_distance: max_distance.max(0.0),
        rms_distance,
        max_point,
        out_of_tolerance_count,
    }
}
