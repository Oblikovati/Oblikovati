// SPDX-License-Identifier: GPL-2.0-only
//! Projected reduced-Newton tangent descent and negative-curvature escape for `#4171`.

use super::{
    NonlinearResult, SolveError, SolveOptions, SolveTermination,
    certificate::{
        CertificateOptions, NonlinearPreferenceDecline, build_augmented_jacobian,
        objective_gradient, preference_gap,
    },
    certificate_hessian::{min_eigenpair_jacobi, reduced_lagrangian_hessian},
    checked, iteration,
};
use crate::{
    linalg::{ColumnPivotedQr, DenseMatrix},
    residual::ResidualBlock,
};

pub(super) enum DescentStep {
    Reached(NonlinearResult),
    Stationary(NonlinearResult),
    Declined(NonlinearPreferenceDecline),
}

pub(super) fn descend_to_stationary(
    mut solution: NonlinearResult,
    blocks: &[ResidualBlock<'_>],
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    options: CertificateOptions,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<DescentStep, SolveError> {
    for _ in 0..options.solve.max_iterations {
        if cancelled() {
            return Ok(DescentStep::Declined(NonlinearPreferenceDecline::Cancelled));
        }
        let (_, reached) = preference_gap(
            &solution.values,
            preferences,
            options.solve.relative_tolerance,
        );
        if reached {
            return Ok(DescentStep::Reached(solution));
        }
        let Some((newton_dir, steepest_dir, current_kkt)) =
            tangent_descent_directions(&solution, blocks, constants, preferences, options)?
        else {
            return Ok(DescentStep::Stationary(solution));
        };
        let current_obj = preference_objective(&solution.values, preferences);
        let next = match newton_dir {
            Some(dir) => match line_search_tangent(
                &solution,
                &dir,
                current_obj,
                current_kkt,
                blocks,
                constants,
                preferences,
                options.solve,
                cancelled,
            )? {
                Some(step) => Some(step),
                None => line_search_tangent(
                    &solution,
                    &steepest_dir,
                    current_obj,
                    current_kkt,
                    blocks,
                    constants,
                    preferences,
                    options.solve,
                    cancelled,
                )?,
            },
            None => line_search_tangent(
                &solution,
                &steepest_dir,
                current_obj,
                current_kkt,
                blocks,
                constants,
                preferences,
                options.solve,
                cancelled,
            )?,
        };
        let Some(next) = next else {
            return Ok(DescentStep::Stationary(solution));
        };
        solution = next;
    }
    Ok(DescentStep::Stationary(solution))
}

type DescentDirections = (Option<Vec<f64>>, Vec<f64>, f64);

fn tangent_descent_directions(
    solution: &NonlinearResult,
    blocks: &[ResidualBlock<'_>],
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    options: CertificateOptions,
) -> Result<Option<DescentDirections>, SolveError> {
    let n = solution.values.len();
    let jacobian = build_augmented_jacobian(solution, constants);
    let total_rows = jacobian.len();
    let qr = ColumnPivotedQr::factor(
        &DenseMatrix::new(n, jacobian)?.transpose(),
        options.solve.rank_tolerance,
    )?;
    if qr.rank() < total_rows || n == qr.rank() {
        return Ok(None);
    }
    let grad = objective_gradient(&solution.values, preferences);
    let proj_grad = qr.project_orthogonal(&grad)?;
    let proj_inf = proj_grad.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    const KKT_STOP_TOL_RATIO: f64 = 1e-2; // tol:numerical stationarity stopping ratio relative to constraint solve tolerance
    let stop_tol =
        (options.solve.relative_tolerance * KKT_STOP_TOL_RATIO).min(options.kkt_tolerance);
    if proj_inf <= stop_tol {
        return Ok(None);
    }
    let steepest: Vec<f64> = proj_grad.into_iter().map(|v| -v).collect();
    let free = n - qr.rank();
    let newton = if free <= 16 {
        try_reduced_newton_direction(
            solution,
            blocks,
            constants,
            preferences,
            &qr,
            &grad,
            options,
        )?
    } else {
        None
    };
    Ok(Some((newton, steepest, proj_inf)))
}

fn try_reduced_newton_direction(
    solution: &NonlinearResult,
    blocks: &[ResidualBlock<'_>],
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    qr: &ColumnPivotedQr,
    grad: &[f64],
    options: CertificateOptions,
) -> Result<Option<Vec<f64>>, SolveError> {
    let authored_rows = solution.evaluation.jacobian().len();
    let total_rows = authored_rows + constants.len();
    let neg_grad: Vec<f64> = grad.iter().map(|v| -v).collect();
    let multipliers = if total_rows == 0 {
        Vec::new()
    } else {
        qr.least_squares(&neg_grad)?
    };
    let basis = qr.nullspace_basis()?;
    let hz = reduced_lagrangian_hessian(
        &solution.values,
        blocks,
        preferences,
        &multipliers[..authored_rows],
        &basis,
        options.finite_diff_step,
    )?;
    let (min_eig, _) = min_eigenpair_jacobi(&hz)?;
    const REDUCED_HESSIAN_POS_DEF_FLOOR: f64 = 1e-3; // tol:numerical minimum positive reduced Hessian eigenvalue before Levenberg shift
    let shift = if min_eig > REDUCED_HESSIAN_POS_DEF_FLOOR {
        0.0
    } else {
        -min_eig + 1.0
    };
    let mut shifted = hz;
    for (i, row) in shifted.iter_mut().enumerate() {
        row[i] += shift;
    }
    let gz: Vec<f64> = basis
        .iter()
        .map(|z| -z.iter().zip(grad).map(|(a, b)| a * b).sum::<f64>())
        .collect();
    let hz_qr = ColumnPivotedQr::factor(
        &DenseMatrix::new(basis.len(), shifted)?,
        options.solve.rank_tolerance,
    )?;
    if hz_qr.rank() < basis.len() {
        return Ok(None);
    }
    let pz = hz_qr.least_squares(&gz)?;
    let mut dir = vec![0.0; solution.values.len()];
    for (z, &coeff) in basis.iter().zip(&pz) {
        for (d, &zi) in dir.iter_mut().zip(z) {
            *d += coeff * zi;
        }
    }
    let directional: f64 = dir.iter().zip(grad).map(|(d, g)| d * g).sum();
    Ok((directional < 0.0).then_some(dir))
}

#[allow(clippy::too_many_arguments)]
fn line_search_tangent(
    current: &NonlinearResult,
    direction: &[f64],
    current_obj: f64,
    current_kkt: f64,
    blocks: &[ResidualBlock<'_>],
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    solve_opts: SolveOptions,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    // Tighten manifold projection so residual drift cannot mask O(kkt^2) objective decreases near optima (#4171).
    const TIGHT_PROJECTION_RATIO: f64 = 1e-3; // tol:numerical tighter manifold projection multiplier
    const TIGHT_PROJECTION_FLOOR: f64 = 1e-14; // tol:numerical binary64 precision floor for projection
    let tight_opts = SolveOptions {
        relative_tolerance: (solve_opts.relative_tolerance * TIGHT_PROJECTION_RATIO)
            .clamp(TIGHT_PROJECTION_FLOOR, solve_opts.relative_tolerance),
        ..solve_opts
    };
    let mut alpha = 1.0_f64;
    for _ in 0..24 {
        if cancelled() {
            return Ok(None);
        }
        let trial: Vec<f64> = current
            .values
            .iter()
            .zip(direction)
            .map(|(&x, &d)| checked(x + alpha * d, "tangent trial"))
            .collect::<Result<_, _>>()?;
        let next = project_trial(&trial, blocks, constants, tight_opts, solve_opts, cancelled)?;
        if next.termination == SolveTermination::Converged
            && accepts_descent_step(
                &next,
                current_obj,
                current_kkt,
                constants,
                preferences,
                solve_opts,
            )?
        {
            return Ok(Some(next));
        }
        alpha *= 0.5;
    }
    Ok(None)
}

fn project_trial(
    trial: &[f64],
    blocks: &[ResidualBlock<'_>],
    constants: &[(usize, f64)],
    tight_opts: SolveOptions,
    fallback_opts: SolveOptions,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<NonlinearResult, SolveError> {
    let tight = iteration::run(trial, blocks, constants, tight_opts, cancelled)?;
    if tight.termination == SolveTermination::Converged {
        return Ok(tight);
    }
    iteration::run(trial, blocks, constants, fallback_opts, cancelled)
}

fn accepts_descent_step(
    next: &NonlinearResult,
    current_obj: f64,
    current_kkt: f64,
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    solve_opts: SolveOptions,
) -> Result<bool, SolveError> {
    let next_obj = preference_objective(&next.values, preferences);
    if next_obj < current_obj {
        return Ok(true);
    }
    let slack = solve_opts.relative_tolerance * 1e2 * (1.0 + current_obj);
    if next_obj > current_obj + slack {
        return Ok(false);
    }
    let next_kkt = projected_grad_norm(next, constants, preferences, solve_opts.rank_tolerance)?;
    Ok(next_kkt < current_kkt * 0.5)
}

fn projected_grad_norm(
    solution: &NonlinearResult,
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    rank_tolerance: f64,
) -> Result<f64, SolveError> {
    let n = solution.values.len();
    let jacobian = build_augmented_jacobian(solution, constants);
    let qr = ColumnPivotedQr::factor(&DenseMatrix::new(n, jacobian)?.transpose(), rank_tolerance)?;
    let grad = objective_gradient(&solution.values, preferences);
    let proj = qr.project_orthogonal(&grad)?;
    Ok(proj.iter().fold(0.0_f64, |m, v| m.max(v.abs())))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn try_negative_curvature_escape(
    current: &NonlinearResult,
    basis: &[Vec<f64>],
    eigenvec: &[f64],
    current_dist: f64,
    blocks: &[ResidualBlock<'_>],
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    solve_opts: SolveOptions,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let n = current.values.len();
    let mut tangent = vec![0.0; n];
    for (col, &coeff) in basis.iter().zip(eigenvec) {
        for i in 0..n {
            tangent[i] += coeff * col[i];
        }
    }
    let current_obj = preference_objective(&current.values, preferences);
    let scale = current_dist.clamp(0.1, 2.0);
    for sign in [1.0_f64, -1.0_f64] {
        for mult in [0.5_f64, 1.0, 0.2, 0.05] {
            if cancelled() {
                return Ok(None);
            }
            let step = sign * scale * mult;
            let trial: Vec<f64> = current
                .values
                .iter()
                .zip(&tangent)
                .map(|(&x, &t)| checked(x + step * t, "escape trial"))
                .collect::<Result<_, _>>()?;
            let next = iteration::run(&trial, blocks, constants, solve_opts, cancelled)?;
            if next.termination == SolveTermination::Converged
                && preference_objective(&next.values, preferences) < current_obj
            {
                return Ok(Some(next));
            }
        }
    }
    Ok(None)
}

pub(super) fn preference_objective(values: &[f64], preferences: &[(usize, f64)]) -> f64 {
    preferences
        .iter()
        .map(|&(idx, target)| {
            let d = values[idx] - target;
            0.5 * d * d
        })
        .sum()
}

/// Refine a near-exact tangent approach (`dist < 1e-3`) by solving constraints with targets pinned.
pub(super) fn try_exact_target_snap(
    current: &NonlinearResult,
    blocks: &[ResidualBlock<'_>],
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    solve_opts: SolveOptions,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let mut combined = constants.to_vec();
    let mut seed = current.values.clone();
    for &(idx, target) in preferences {
        if constants.iter().any(|&(c_idx, _)| c_idx == idx) {
            return Ok(None);
        }
        combined.push((idx, target));
        seed[idx] = target;
    }
    let snapped = iteration::run(&seed, blocks, &combined, solve_opts, cancelled)?;
    if snapped.termination == SolveTermination::Converged {
        let verified = iteration::run(&snapped.values, blocks, constants, solve_opts, cancelled)?;
        if verified.termination == SolveTermination::Converged
            && preference_gap(&verified.values, preferences, solve_opts.relative_tolerance).1
        {
            return Ok(Some(verified));
        }
    }
    Ok(None)
}

pub(super) fn validate_certificate_inputs(
    initial: &[f64],
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    bounds: &[[f64; 2]],
    options: CertificateOptions,
) -> Result<(), SolveError> {
    if bounds.len() != initial.len() {
        return Err(SolveError::Options(format!(
            "domain bounds len {}: expected {} variables",
            bounds.len(),
            initial.len()
        )));
    }
    for (idx, &[lo, hi]) in bounds.iter().enumerate() {
        if !lo.is_finite() || !hi.is_finite() || lo > hi {
            return Err(SolveError::Options(format!(
                "domain bound {idx} [{lo:?}, {hi:?}]: expected finite ordered interval"
            )));
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for &(idx, target) in preferences {
        if idx >= initial.len() || !target.is_finite() || !seen.insert(idx) {
            return Err(SolveError::Options(format!(
                "preference ({idx}, {target:?}): expected unique in-range coordinate and finite target"
            )));
        }
    }
    for &(idx, val) in constants {
        if idx >= initial.len() || !val.is_finite() {
            return Err(SolveError::Options(format!(
                "constant ({idx}, {val:?}): expected in-range coordinate and finite value"
            )));
        }
    }
    if !options.kkt_tolerance.is_finite()
        || options.kkt_tolerance <= 0.0
        || !options.curvature_tolerance.is_finite()
        || options.curvature_tolerance <= 0.0
        || !options.finite_diff_step.is_finite()
        || options.finite_diff_step <= 0.0
    {
        return Err(SolveError::Options(
            "certificate tolerances and finite_diff_step: expected finite positive values".into(),
        ));
    }
    Ok(())
}
