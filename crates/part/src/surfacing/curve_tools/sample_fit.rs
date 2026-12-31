// SPDX-License-Identifier: GPL-2.0-only
//! Fit a curve through places that a rule gives, until the curve follows the rule between them.
use crate::{surfacing::curves::NurbsCurve3D, vec3};

/// The numbers of places, from coarse to fine.
const SAMPLES: [usize; 4] = [17, 33, 65, 129];
/// The largest distance between the curve and the rule, in cm.
const FIT_TOL: f64 = 1e-4; // tol:approx

/// The curve through `at(0)` to `at(1)`, with more places until it is near enough to the rule.
///
/// # Example
/// ```ignore
/// let line = fit_through(|r| Ok([r, 0.0, 0.0]))?;
/// ```
pub(crate) fn fit_through(
    at: impl Fn(f64) -> Result<[f64; 3], String>,
) -> Result<NurbsCurve3D, String> {
    let mut distance = f64::INFINITY;
    for count in SAMPLES {
        let (fitted, gap) = fit_with(count, &at)?;
        if gap <= FIT_TOL {
            return Ok(fitted);
        }
        distance = gap;
    }
    Err(format!(
        "fitted curve is {distance:e} cm away from its places: expected at most {FIT_TOL:e} cm"
    ))
}

fn fit_with(
    count: usize,
    at: &impl Fn(f64) -> Result<[f64; 3], String>,
) -> Result<(NurbsCurve3D, f64), String> {
    let ratios: Vec<f64> = evenly(count).collect();
    let points = ratios
        .iter()
        .map(|r| at(*r))
        .collect::<Result<Vec<_>, _>>()?;
    let fitted = NurbsCurve3D::through_at(3, &points, &ratios)?;
    let mut largest = 0.0_f64;
    for r in evenly(4 * count) {
        largest = largest.max(vec3::dist(fitted.eval(r), at(r)?));
    }
    Ok((fitted, largest))
}

fn evenly(count: usize) -> impl Iterator<Item = f64> {
    (0..count).map(move |step| step as f64 / (count - 1) as f64)
}
