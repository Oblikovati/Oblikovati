// SPDX-License-Identifier: GPL-2.0-only
//! Cubic interpolation of a curve on a surface, with more samples only where the 3D error is too
//! large (#4426).

use super::{
    TrimExtendError,
    cos::{CurveOnSurface2D, CurveProjection, RESIDUAL_LIMIT, hypot2},
};
use crate::surfacing::primary_surfaces::basis::{
    averaged_clamped_knots, basis_functions, find_span,
};

/// Each round halves an interval, thus a corner of the curve converges by a factor of two.
const MAX_ROUNDS: usize = 24;
const MAX_SAMPLES: usize = 4096;
const CHECKS_PER_INTERVAL: [f64; 3] = [0.25, 0.5, 0.75];

#[derive(Clone, Copy)]
struct FootSample {
    alpha: f64,
    uv: [f64; 2],
}

/// Interpolate the projection until the worst 3D error is below [`RESIDUAL_LIMIT`].
pub(super) fn fit_projection(
    projection: &CurveProjection<'_>,
) -> Result<CurveOnSurface2D, TrimExtendError> {
    let mut samples = first_samples(projection)?;
    let mut worst = f64::INFINITY;
    for _ in 0..MAX_ROUNDS {
        let mut cos = fit_samples(&samples)?;
        let errors = interval_errors(projection, &cos, &samples)?;
        worst = errors.iter().copied().fold(0.0, f64::max);
        if worst < RESIDUAL_LIMIT {
            cos.max_3d_residual = worst;
            return Ok(cos);
        }
        samples = refine(projection, &samples, &errors)?;
        if samples.len() > MAX_SAMPLES {
            break;
        }
    }
    Err(fit_converge_err(worst, samples.len()))
}

fn fit_converge_err(worst: f64, count: usize) -> TrimExtendError {
    TrimExtendError::SolverDidNotConverge(format!(
        "COS projection 3D residual {worst:.3e} exceeded limit {RESIDUAL_LIMIT:.1e} with {count} samples"
    ))
}

/// Uniform samples and the knots of the curve, because a curve can have a corner at a knot.
fn first_samples(projection: &CurveProjection<'_>) -> Result<Vec<FootSample>, TrimExtendError> {
    let curve = projection.curve;
    let (t0, t1) = curve.domain();
    let count = (curve.control_points.len() * 4).clamp(16, 64);
    let uniform = (0..=count).map(|i| i as f64 / count as f64);
    let knots = curve.knots.iter().map(|knot| (knot - t0) / (t1 - t0));
    let mut alphas: Vec<f64> = uniform
        .chain(knots.filter(|alpha| (0.0..=1.0).contains(alpha)))
        .collect();
    alphas.sort_by(f64::total_cmp);
    alphas.dedup_by(|next, kept| *next - *kept < crate::tolerances::ULTRA_FINE_TOL);
    let mut seed = None;
    let feet = alphas.into_iter().map(|alpha| {
        let uv = projection.foot(alpha, seed)?;
        seed = Some(uv);
        Ok(FootSample { alpha, uv })
    });
    feet.collect()
}

fn fit_samples(samples: &[FootSample]) -> Result<CurveOnSurface2D, TrimExtendError> {
    let (alphas, points): (Vec<f64>, Vec<[f64; 2]>) =
        samples.iter().map(|item| (item.alpha, item.uv)).unzip();
    fit_uv_bspline_with_params(&points, &alphas)
}

fn interval_errors(
    projection: &CurveProjection<'_>,
    cos: &CurveOnSurface2D,
    samples: &[FootSample],
) -> Result<Vec<f64>, TrimExtendError> {
    let worst_in = |pair: &[FootSample]| {
        let (start, length) = (pair[0].alpha, pair[1].alpha - pair[0].alpha);
        let mut worst = 0.0_f64;
        for part in CHECKS_PER_INTERVAL {
            worst = worst.max(projection.residual(cos, start + part * length)?);
        }
        Ok(worst)
    };
    samples.windows(2).map(worst_in).collect()
}

/// Halve each interval with an error above the limit; keep the feet that are already known.
fn refine(
    projection: &CurveProjection<'_>,
    samples: &[FootSample],
    errors: &[f64],
) -> Result<Vec<FootSample>, TrimExtendError> {
    let mut refined = Vec::with_capacity(samples.len() * 2);
    for (pair, error) in samples.windows(2).zip(errors) {
        refined.push(pair[0]);
        if *error >= RESIDUAL_LIMIT {
            let alpha = 0.5 * (pair[0].alpha + pair[1].alpha);
            let uv = projection.foot(alpha, Some(pair[0].uv))?;
            refined.push(FootSample { alpha, uv });
        }
    }
    refined.extend(samples.last());
    Ok(refined)
}

pub(super) fn fit_uv_bspline(uv_pts: &[[f64; 2]]) -> Result<CurveOnSurface2D, TrimExtendError> {
    let params = centripetal_params_2d(uv_pts);
    fit_uv_bspline_with_params(uv_pts, &params)
}

fn fit_uv_bspline_with_params(
    uv_pts: &[[f64; 2]],
    params: &[f64],
) -> Result<CurveOnSurface2D, TrimExtendError> {
    let n = uv_pts.len();
    if n < 2 || params.len() != n {
        let msg = format!("need at least 2 UV points with matching params to fit COS, got {n}");
        return Err(TrimExtendError::InvalidInput(msg));
    }
    let degree = (n - 1).min(3);
    let knots = averaged_clamped_knots(params, degree);
    let rows = banded_collocation(params, degree, &knots);
    let control_points = solve_banded(rows, uv_pts.to_vec(), degree)?;
    Ok(CurveOnSurface2D {
        degree,
        control_points,
        knots,
        max_3d_residual: 0.0,
    })
}

fn banded_collocation(params: &[f64], degree: usize, knots: &[f64]) -> Vec<Vec<f64>> {
    let n = params.len();
    let mut rows = vec![vec![0.0; 2 * degree + 1]; n];
    for (row, &u) in params.iter().enumerate() {
        let span = find_span(n, degree, u, knots);
        let basis = basis_functions(span, u, degree, knots);
        for (j, &value) in basis.iter().enumerate() {
            rows[row][span + j - row] = value;
        }
    }
    rows
}

/// Solve a collocation system in linear time. `rows[i][j]` is the column `i + j - half`. The
/// matrix is totally positive, thus the elimination needs no pivoting.
fn solve_banded(
    mut rows: Vec<Vec<f64>>,
    mut values: Vec<[f64; 2]>,
    half: usize,
) -> Result<Vec<[f64; 2]>, TrimExtendError> {
    let n = rows.len();
    for col in 0..n {
        let pivot = rows[col][half];
        if pivot.abs() < crate::tolerances::ULTRA_FINE_TOL {
            let msg = format!("singular banded matrix at column {col} (pivot {pivot:.3e})");
            return Err(TrimExtendError::SolverDidNotConverge(msg));
        }
        for below in 1..=half.min(n - 1 - col) {
            eliminate(&mut rows, &mut values, (col, below), half);
        }
    }
    back_substitute_banded(&rows, &mut values, half);
    Ok(values)
}

fn back_substitute_banded(rows: &[Vec<f64>], values: &mut [[f64; 2]], half: usize) {
    let n = rows.len();
    for row in (0..n).rev() {
        let above: Vec<(f64, [f64; 2])> = (1..=half.min(n - 1 - row))
            .map(|step| (rows[row][half + step], values[row + step]))
            .collect();
        let pivot = rows[row][half];
        for (axis, value) in values[row].iter_mut().enumerate() {
            let known: f64 = above.iter().map(|(factor, at)| factor * at[axis]).sum();
            *value = (*value - known) / pivot;
        }
    }
}

fn eliminate(
    rows: &mut [Vec<f64>],
    values: &mut [[f64; 2]],
    (col, below): (usize, usize),
    half: usize,
) {
    let (head, tail) = rows.split_at_mut(col + 1);
    let (pivot, target) = (&head[col], &mut tail[below - 1]);
    let factor = target[half - below] / pivot[half];
    for step in 0..=half {
        target[half - below + step] -= factor * pivot[half + step];
    }
    let [x, y] = values[col];
    values[col + below][0] -= factor * x;
    values[col + below][1] -= factor * y;
}

fn centripetal_params_2d(pts: &[[f64; 2]]) -> Vec<f64> {
    let n = pts.len();
    let mut total = 0.0;
    let mut cum = vec![total];
    for pair in pts.array_windows::<2>() {
        let d = hypot2(pair[1], pair[0]).max(crate::tolerances::SINGULARITY_TOL);
        total += d.sqrt();
        cum.push(total);
    }
    if total <= crate::tolerances::ULTRA_FINE_TOL {
        return (0..n).map(|i| i as f64 / (n - 1) as f64).collect();
    }
    cum.into_iter().map(|c| c / total).collect()
}
