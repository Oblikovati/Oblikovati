// SPDX-License-Identifier: GPL-2.0-only
//! Projected reduced-Newton tangent descent and negative-curvature escape for `#4171`.

use super::{
    NonlinearResult, SolveError, SolveOptions, SolveTermination,
    certificate_hessian::{min_eigenpair_jacobi, reduced_lagrangian_hessian},
    certificate_types::{
        CertificateOptions, DescentProblem, NonlinearPreferenceDecline, build_augmented_jacobian,
        objective_gradient, preference_gap, preference_objective,
    },
    checked, iteration,
};
use crate::linalg::{ColumnPivotedQr, DenseMatrix};

pub(super) enum DescentStep {
    Reached(NonlinearResult),
    Stationary(NonlinearResult),
    Declined(NonlinearPreferenceDecline),
}

struct DescentDirections {
    newton: Option<Vec<f64>>,
    steepest: Vec<f64>,
    kkt_norm: f64,
}

enum IterationOutcome {
    Continue(NonlinearResult),
    Stop(DescentStep),
}

pub(super) fn descend_to_stationary(
    mut solution: NonlinearResult,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<DescentStep, SolveError> {
    for _ in 0..problem.options.solve.max_iterations {
        match advance_descent_iteration(solution, problem, cancelled)? {
            IterationOutcome::Continue(next) => solution = next,
            IterationOutcome::Stop(step) => return Ok(step),
        }
    }
    Ok(DescentStep::Stationary(solution))
}

fn advance_descent_iteration(
    solution: NonlinearResult,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<IterationOutcome, SolveError> {
    if cancelled() {
        return Ok(IterationOutcome::Stop(DescentStep::Declined(
            NonlinearPreferenceDecline::Cancelled,
        )));
    }
    let tol = problem.options.solve.relative_tolerance;
    if preference_gap(&solution.values, problem.preferences, tol).1 {
        return Ok(IterationOutcome::Stop(DescentStep::Reached(solution)));
    }
    let Some(dirs) = tangent_descent_directions(&solution, problem)? else {
        return Ok(IterationOutcome::Stop(DescentStep::Stationary(solution)));
    };
    let next = search_descent_directions(&solution, &dirs, problem, cancelled)?;
    Ok(match next {
        Some(step) => IterationOutcome::Continue(step),
        None => IterationOutcome::Stop(DescentStep::Stationary(solution)),
    })
}

fn search_descent_directions(
    solution: &NonlinearResult,
    dirs: &DescentDirections,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let obj = preference_objective(&solution.values, problem.preferences);
    if let Some(dir) = dirs.newton.as_deref()
        && let Some(step) =
            line_search_tangent(solution, dir, obj, dirs.kkt_norm, problem, cancelled)?
    {
        return Ok(Some(step));
    }
    line_search_tangent(
        solution,
        &dirs.steepest,
        obj,
        dirs.kkt_norm,
        problem,
        cancelled,
    )
}

fn tangent_descent_directions(
    solution: &NonlinearResult,
    problem: DescentProblem<'_>,
) -> Result<Option<DescentDirections>, SolveError> {
    let n = solution.values.len();
    let jacobian = build_augmented_jacobian(solution, problem.constants);
    let total_rows = jacobian.len();
    let qr = ColumnPivotedQr::factor(
        &DenseMatrix::new(n, jacobian)?.transpose(),
        problem.options.solve.rank_tolerance,
    )?;
    if qr.rank() < total_rows || n == qr.rank() {
        return Ok(None);
    }
    build_tangent_directions(solution, &qr, n - qr.rank(), problem)
}

fn build_tangent_directions(
    solution: &NonlinearResult,
    qr: &ColumnPivotedQr,
    free: usize,
    problem: DescentProblem<'_>,
) -> Result<Option<DescentDirections>, SolveError> {
    let grad = objective_gradient(&solution.values, problem.preferences);
    let proj_grad = qr.project_orthogonal(&grad)?;
    let kkt_norm = proj_grad.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    if kkt_norm <= kkt_stop_tolerance(problem.options) {
        return Ok(None);
    }
    let steepest = proj_grad.into_iter().map(|v| -v).collect();
    let newton = if free <= 16 {
        try_reduced_newton_direction(solution, problem, qr, &grad)?
    } else {
        None
    };
    Ok(Some(DescentDirections {
        newton,
        steepest,
        kkt_norm,
    }))
}

fn kkt_stop_tolerance(options: CertificateOptions) -> f64 {
    const KKT_STOP_TOL_RATIO: f64 = 1e-2; // tol:numerical stationarity stopping ratio relative to constraint solve tolerance
    (options.solve.relative_tolerance * KKT_STOP_TOL_RATIO).min(options.kkt_tolerance)
}

fn try_reduced_newton_direction(
    solution: &NonlinearResult,
    problem: DescentProblem<'_>,
    qr: &ColumnPivotedQr,
    grad: &[f64],
) -> Result<Option<Vec<f64>>, SolveError> {
    let authored_rows = solution.evaluation.jacobian().len();
    let multipliers =
        solve_lagrange_multipliers(qr, grad, authored_rows + problem.constants.len())?;
    let basis = qr.nullspace_basis()?;
    let hz = reduced_lagrangian_hessian(
        &solution.values,
        problem.blocks,
        problem.preferences,
        &multipliers[..authored_rows],
        &basis,
        problem.options.finite_diff_step,
    )?;
    let shifted = regularize_reduced_hessian(hz)?;
    solve_reduced_newton_step(&shifted, &basis, grad, problem.options.solve.rank_tolerance)
}

fn solve_lagrange_multipliers(
    qr: &ColumnPivotedQr,
    grad: &[f64],
    total_rows: usize,
) -> Result<Vec<f64>, SolveError> {
    if total_rows == 0 {
        return Ok(Vec::new());
    }
    let neg_grad: Vec<f64> = grad.iter().map(|v| -v).collect();
    Ok(qr.least_squares(&neg_grad)?)
}

fn regularize_reduced_hessian(mut hz: Vec<Vec<f64>>) -> Result<Vec<Vec<f64>>, SolveError> {
    const REDUCED_HESSIAN_POS_DEF_FLOOR: f64 = 1e-3; // tol:numerical minimum positive reduced Hessian eigenvalue before Levenberg shift
    let (min_eig, _) = min_eigenpair_jacobi(&hz)?;
    let shift = if min_eig > REDUCED_HESSIAN_POS_DEF_FLOOR {
        0.0
    } else {
        -min_eig + 1.0
    };
    for (i, row) in hz.iter_mut().enumerate() {
        row[i] += shift;
    }
    Ok(hz)
}

fn solve_reduced_newton_step(
    shifted: &[Vec<f64>],
    basis: &[Vec<f64>],
    grad: &[f64],
    rank_tolerance: f64,
) -> Result<Option<Vec<f64>>, SolveError> {
    let gz: Vec<f64> = basis
        .iter()
        .map(|z| -z.iter().zip(grad).map(|(a, b)| a * b).sum::<f64>())
        .collect();
    let hz_qr = ColumnPivotedQr::factor(
        &DenseMatrix::new(basis.len(), shifted.to_vec())?,
        rank_tolerance,
    )?;
    if hz_qr.rank() < basis.len() {
        return Ok(None);
    }
    let pz = hz_qr.least_squares(&gz)?;
    let dir = combine_basis(basis, &pz, grad.len());
    let directional: f64 = dir.iter().zip(grad).map(|(d, g)| d * g).sum();
    Ok((directional < 0.0).then_some(dir))
}

fn combine_basis(basis: &[Vec<f64>], coeffs: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![0.0; n];
    for (z, &coeff) in basis.iter().zip(coeffs) {
        add_scaled_vec(&mut out, z, coeff);
    }
    out
}

fn add_scaled_vec(out: &mut [f64], basis_col: &[f64], coeff: f64) {
    for (dst, &val) in out.iter_mut().zip(basis_col) {
        *dst += coeff * val;
    }
}

fn line_search_tangent(
    current: &NonlinearResult,
    direction: &[f64],
    current_obj: f64,
    current_kkt: f64,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let tight_opts = tightened_projection_options(problem.options.solve);
    let mut alpha = 1.0_f64;
    for _ in 0..24 {
        if cancelled() {
            return Ok(None);
        }
        let trial = step_along(&current.values, direction, alpha, "tangent trial")?;
        let next = project_trial(&trial, problem, tight_opts, cancelled)?;
        if next.termination == SolveTermination::Converged
            && accepts_descent_step(&next, current_obj, current_kkt, problem)?
        {
            return Ok(Some(next));
        }
        alpha *= 0.5;
    }
    Ok(None)
}

fn tightened_projection_options(solve_opts: SolveOptions) -> SolveOptions {
    // Tighten manifold projection so residual drift cannot mask O(kkt^2) objective decreases near optima (#4171).
    const TIGHT_PROJECTION_RATIO: f64 = 1e-3; // tol:numerical tighter manifold projection multiplier
    const TIGHT_PROJECTION_FLOOR: f64 = 1e-14; // tol:numerical binary64 precision floor for projection
    SolveOptions {
        relative_tolerance: (solve_opts.relative_tolerance * TIGHT_PROJECTION_RATIO)
            .clamp(TIGHT_PROJECTION_FLOOR, solve_opts.relative_tolerance),
        ..solve_opts
    }
}

fn step_along(base: &[f64], dir: &[f64], step: f64, label: &str) -> Result<Vec<f64>, SolveError> {
    base.iter()
        .zip(dir)
        .map(|(&x, &d)| checked(x + step * d, label))
        .collect()
}

fn project_trial(
    trial: &[f64],
    problem: DescentProblem<'_>,
    tight_opts: SolveOptions,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<NonlinearResult, SolveError> {
    let tight = iteration::run(
        trial,
        problem.blocks,
        problem.constants,
        tight_opts,
        cancelled,
    )?;
    if tight.termination == SolveTermination::Converged {
        return Ok(tight);
    }
    iteration::run(
        trial,
        problem.blocks,
        problem.constants,
        problem.options.solve,
        cancelled,
    )
}

fn accepts_descent_step(
    next: &NonlinearResult,
    current_obj: f64,
    current_kkt: f64,
    problem: DescentProblem<'_>,
) -> Result<bool, SolveError> {
    let next_obj = preference_objective(&next.values, problem.preferences);
    if next_obj < current_obj {
        return Ok(true);
    }
    let slack = problem.options.solve.relative_tolerance * 1e2 * (1.0 + current_obj);
    if next_obj > current_obj + slack {
        return Ok(false);
    }
    let next_kkt = projected_grad_norm(next, problem)?;
    Ok(next_kkt < current_kkt * 0.5)
}

fn projected_grad_norm(
    solution: &NonlinearResult,
    problem: DescentProblem<'_>,
) -> Result<f64, SolveError> {
    let n = solution.values.len();
    let jacobian = build_augmented_jacobian(solution, problem.constants);
    let qr = ColumnPivotedQr::factor(
        &DenseMatrix::new(n, jacobian)?.transpose(),
        problem.options.solve.rank_tolerance,
    )?;
    let grad = objective_gradient(&solution.values, problem.preferences);
    let proj = qr.project_orthogonal(&grad)?;
    Ok(proj.iter().fold(0.0_f64, |m, v| m.max(v.abs())))
}

pub(super) fn try_negative_curvature_escape(
    current: &NonlinearResult,
    basis: &[Vec<f64>],
    eigenvec: &[f64],
    current_dist: f64,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let tangent = combine_basis(basis, eigenvec, current.values.len());
    let current_obj = preference_objective(&current.values, problem.preferences);
    let scale = current_dist.clamp(0.1, 2.0);
    for sign in [1.0_f64, -1.0_f64] {
        if let Some(escaped) = try_escape_along_sign(
            current,
            &tangent,
            sign * scale,
            current_obj,
            problem,
            cancelled,
        )? {
            return Ok(Some(escaped));
        }
    }
    Ok(None)
}

fn try_escape_along_sign(
    current: &NonlinearResult,
    tangent: &[f64],
    signed_scale: f64,
    current_obj: f64,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    for mult in [0.5_f64, 1.0, 0.2, 0.05] {
        if cancelled() {
            return Ok(None);
        }
        if let Some(next) = try_escape_step(
            current,
            tangent,
            signed_scale * mult,
            current_obj,
            problem,
            cancelled,
        )? {
            return Ok(Some(next));
        }
    }
    Ok(None)
}

fn try_escape_step(
    current: &NonlinearResult,
    tangent: &[f64],
    step: f64,
    current_obj: f64,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let trial = step_along(&current.values, tangent, step, "escape trial")?;
    let next = iteration::run(
        &trial,
        problem.blocks,
        problem.constants,
        problem.options.solve,
        cancelled,
    )?;
    let improved = next.termination == SolveTermination::Converged
        && preference_objective(&next.values, problem.preferences) < current_obj;
    Ok(improved.then_some(next))
}

struct SnappedSeed {
    seed: Vec<f64>,
    combined: Vec<(usize, f64)>,
}

/// Refine a near-exact tangent approach (`dist < 1e-3`) by solving constraints with targets pinned.
pub(super) fn try_exact_target_snap(
    current: &NonlinearResult,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let Some(snapped_seed) = build_snapped_seed(current, problem) else {
        return Ok(None);
    };
    let solve_opts = problem.options.solve;
    let snapped = iteration::run(
        &snapped_seed.seed,
        problem.blocks,
        &snapped_seed.combined,
        solve_opts,
        cancelled,
    )?;
    if snapped.termination != SolveTermination::Converged {
        return Ok(None);
    }
    verify_snapped_solution(&snapped.values, problem, cancelled)
}

fn build_snapped_seed(
    current: &NonlinearResult,
    problem: DescentProblem<'_>,
) -> Option<SnappedSeed> {
    let mut combined = problem.constants.to_vec();
    let mut seed = current.values.clone();
    for &(idx, target) in problem.preferences {
        if problem.constants.iter().any(|&(c_idx, _)| c_idx == idx) {
            return None;
        }
        combined.push((idx, target));
        seed[idx] = target;
    }
    Some(SnappedSeed { seed, combined })
}

fn verify_snapped_solution(
    snapped_values: &[f64],
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let solve_opts = problem.options.solve;
    let verified = iteration::run(
        snapped_values,
        problem.blocks,
        problem.constants,
        solve_opts,
        cancelled,
    )?;
    let reached = verified.termination == SolveTermination::Converged
        && preference_gap(
            &verified.values,
            problem.preferences,
            solve_opts.relative_tolerance,
        )
        .1;
    Ok(reached.then_some(verified))
}
