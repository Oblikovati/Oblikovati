// SPDX-License-Identifier: GPL-2.0-only
//! Divide a curve or a surface at one parameter without a change of its shape (#4405).
//!
//! The pieces keep their part of the parameter range. A closed source stays in one piece, and its
//! start and end move to the parameter.

use super::{
    curve_edit::detach_curve_at, curve_math::KNOT_EPS,
    surface_align_refine::transform_surface_curves,
};
use crate::{
    surfacing::{curves::NurbsCurve3D, primary_surfaces::NurbsSurfacePatch},
    tolerances::{CONFUSION_TOL, SINGULARITY_TOL},
    vec3,
};

/// Divide `curve` at the fraction `at` of its parameter range.
/// Example: `let pieces = detach_curve(&curve, 0.5)?;`.
pub fn detach_curve(curve: &NurbsCurve3D, at: f64) -> Result<Vec<NurbsCurve3D>, String> {
    let u = parameter_at(curve.domain(), at)?;
    let points = &curve.control_points;
    if vec3::dist(points[0], points[points.len() - 1]) <= CONFUSION_TOL {
        return Ok(vec![reopen_curve(curve, u)?]);
    }
    let (start, end) = detach_curve_at(curve, u)?;
    Ok(vec![start, end])
}

/// Divide `patch` along the isoparametric curve at the fraction `at` of its V range (`in_v`) or
/// of its U range.
/// Example: `let pieces = detach_patch(&patch, false, 0.5)?;`.
pub fn detach_patch(
    patch: &NurbsSurfacePatch,
    in_v: bool,
    at: f64,
) -> Result<Vec<NurbsSurfacePatch>, String> {
    let ranges = [patch.u_domain(), patch.v_domain()];
    let u = parameter_at(ranges[usize::from(in_v)], at)?;
    let part = |take: fn(&NurbsCurve3D, f64) -> Result<NurbsCurve3D, String>| {
        let degrees = (patch.u_degree, patch.v_degree);
        transform_surface_curves(patch, !in_v, degrees.0, degrees.1, |curve| take(curve, u))
    };
    if is_closed(patch, in_v) {
        return Ok(vec![part(reopen_curve)?]);
    }
    let start = part(|curve, u| Ok(detach_curve_at(curve, u)?.0))?;
    let end = part(|curve, u| Ok(detach_curve_at(curve, u)?.1))?;
    Ok(vec![start, end])
}

fn parameter_at((start, end): (f64, f64), at: f64) -> Result<f64, String> {
    let u = start + at * (end - start);
    let is_inside = at.is_finite() && u > start + KNOT_EPS && u < end - KNOT_EPS;
    is_inside
        .then_some(u)
        .ok_or_else(|| format!("detach parameter {at}: expected a value between 0 and 1"))
}

/// Whether the first and the last row of control points are the same, with the same weights.
fn is_closed(patch: &NurbsSurfacePatch, in_v: bool) -> bool {
    let (last_u, last_v) = (patch.poles_u() - 1, patch.poles_v() - 1);
    let is_same = |a: (usize, usize), b: (usize, usize)| {
        let gap = vec3::dist(patch.cv_grid[a.0][a.1], patch.cv_grid[b.0][b.1]);
        let weights = patch.weights.as_ref();
        let turn = weights.map_or(0.0, |w| w[a.0][a.1] - w[b.0][b.1]);
        gap <= CONFUSION_TOL && turn.abs() <= SINGULARITY_TOL
    };
    match in_v {
        true => (0..=last_u).all(|iu| is_same((iu, 0), (iu, last_v))),
        false => (0..=last_v).all(|iv| is_same((0, iv), (last_u, iv))),
    }
}

/// Move the start and the end of a closed curve to `u`.
fn reopen_curve(curve: &NurbsCurve3D, u: f64) -> Result<NurbsCurve3D, String> {
    let (start, end) = curve.domain();
    let (before, after) = detach_curve_at(curve, u)?;
    let mut knots = after.knots[..after.knots.len() - 1].to_vec();
    let next = &before.knots[(curve.degree + 1)..];
    knots.extend(next.iter().map(|knot| knot + (end - start)));
    let points = [&after.control_points[..], &before.control_points[1..]].concat();
    let weights = joined_weights(after.weights.as_deref(), before.weights.as_deref());
    NurbsCurve3D::from_explicit(curve.degree, points, weights, knots)
}

/// One factor on all weights of a curve does not change its shape, thus the second part gets the
/// weight that the first part has where they meet.
fn joined_weights(first: Option<&[f64]>, second: Option<&[f64]>) -> Option<Vec<f64>> {
    let (first, second) = (first?, second?);
    let factor = first[first.len() - 1] / second[0];
    let scaled = second[1..].iter().map(|weight| weight * factor);
    Some(first.iter().copied().chain(scaled).collect())
}

#[cfg(test)]
#[path = "detach_tests.rs"]
mod tests;
