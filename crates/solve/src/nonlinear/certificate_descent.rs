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

pub(super) struct EscapeBasis<'a> {
    pub(super) basis: &'a [Vec<f64>],
    pub(super) eigenvec: &'a [f64],
    pub(super) current_dist: f64,
}

#[derive(Clone, Copy)]
struct LineSearchState {
    current_obj: f64,
    current_kkt: f64,
}

#[derive(Clone, Copy)]
struct EscapeLine<'a> {
    tangent: &'a [f64],
    current_obj: f64,
}

fn run_iteration(
    values: &[f64],
    problem: DescentProblem<'_>,
    opts: SolveOptions,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<NonlinearResult, SolveError> {
    iteration::run(values, problem.blocks, problem.constants, opts, cancelled)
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
    if let Some(stop) = check_descent_stop(&solution, problem, cancelled) {
        return Ok(IterationOutcome::Stop(stop));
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

fn check_descent_stop(
    solution: &NonlinearResult,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Option<DescentStep> {
    if cancelled() {
        return Some(DescentStep::Declined(NonlinearPreferenceDecline::Cancelled));
    }
    let tol = problem.options.solve.relative_tolerance;
    preference_gap(&solution.values, problem.preferences, tol)
        .1
        .then(|| DescentStep::Reached(solution.clone()))
}

fn search_descent_directions(
    solution: &NonlinearResult,
    dirs: &DescentDirections,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let state = LineSearchState {
        current_obj: preference_objective(&solution.values, problem.preferences),
        current_kkt: dirs.kkt_norm,
    };
    if let Some(dir) = dirs.newton.as_deref()
        && let Some(step) = line_search_tangent(solution, dir, state, problem, cancelled)?
    {
        return Ok(Some(step));
    }
    line_search_tangent(solution, &dirs.steepest, state, problem, cancelled)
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
    let newton = maybe_newton_direction(solution, problem, qr, &grad, free)?;
    Ok(Some(DescentDirections {
        newton,
        steepest,
        kkt_norm,
    }))
}

fn maybe_newton_direction(
    solution: &NonlinearResult,
    problem: DescentProblem<'_>,
    qr: &ColumnPivotedQr,
    grad: &[f64],
    free: usize,
) -> Result<Option<Vec<f64>>, SolveError> {
    if free > 16 {
        return Ok(None);
    }
    try_reduced_newton_direction(solution, problem, qr, grad)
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
    let total_rows = authored_rows + problem.constants.len();
    let multipliers = solve_lagrange_multipliers(qr, grad, total_rows)?;
    let basis = qr.nullspace_basis()?;
    let hz = compute_reduced_hessian(solution, problem, &multipliers[..authored_rows], &basis)?;
    let shifted = regularize_reduced_hessian(hz)?;
    solve_reduced_newton_step(&shifted, &basis, grad, problem.options.solve.rank_tolerance)
}

fn compute_reduced_hessian(
    solution: &NonlinearResult,
    problem: DescentProblem<'_>,
    multipliers: &[f64],
    basis: &[Vec<f64>],
) -> Result<Vec<Vec<f64>>, SolveError> {
    reduced_lagrangian_hessian(
        &solution.values,
        problem.blocks,
        problem.preferences,
        multipliers,
        basis,
        problem.options.finite_diff_step,
    )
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
    let gz = reduced_neg_gradient(basis, grad);
    let mat = DenseMatrix::new(basis.len(), shifted.to_vec())?;
    let hz_qr = ColumnPivotedQr::factor(&mat, rank_tolerance)?;
    if hz_qr.rank() < basis.len() {
        return Ok(None);
    }
    let dir = combine_basis(basis, &hz_qr.least_squares(&gz)?, grad.len());
    let directional: f64 = dir.iter().zip(grad).map(|(d, g)| d * g).sum();
    Ok((directional < 0.0).then_some(dir))
}

fn reduced_neg_gradient(basis: &[Vec<f64>], grad: &[f64]) -> Vec<f64> {
    basis
        .iter()
        .map(|z| -z.iter().zip(grad).map(|(a, b)| a * b).sum::<f64>())
        .collect()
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
    state: LineSearchState,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let tight_opts = tightened_projection_options(problem.options.solve);
    for shift in 0..24 {
        if cancelled() {
            return Ok(None);
        }
        let alpha = 0.5_f64.powi(shift);
        let trial = step_along(&current.values, direction, alpha, "tangent trial")?;
        if let Some(next) = try_tangent_trial(&trial, state, problem, tight_opts, cancelled)? {
            return Ok(Some(next));
        }
    }
    Ok(None)
}

fn try_tangent_trial(
    trial: &[f64],
    state: LineSearchState,
    problem: DescentProblem<'_>,
    tight_opts: SolveOptions,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let next = project_trial(trial, problem, tight_opts, cancelled)?;
    let accepted = next.termination == SolveTermination::Converged
        && accepts_descent_step(&next, state.current_obj, state.current_kkt, problem)?;
    Ok(accepted.then_some(next))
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
    let tight = run_iteration(trial, problem, tight_opts, cancelled)?;
    if tight.termination == SolveTermination::Converged {
        return Ok(tight);
    }
    run_iteration(trial, problem, problem.options.solve, cancelled)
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
    target: EscapeBasis<'_>,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let tangent = combine_basis(target.basis, target.eigenvec, current.values.len());
    let current_obj = preference_objective(&current.values, problem.preferences);
    let line = EscapeLine {
        tangent: &tangent,
        current_obj,
    };
    let scale = target.current_dist.clamp(0.1, 2.0);
    for sign in [1.0_f64, -1.0_f64] {
        if let Some(esc) = try_escape_along_sign(current, line, sign * scale, problem, cancelled)? {
            return Ok(Some(esc));
        }
    }
    Ok(None)
}

fn try_escape_along_sign(
    current: &NonlinearResult,
    line: EscapeLine<'_>,
    signed_scale: f64,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    for mult in [0.5_f64, 1.0, 0.2, 0.05] {
        if cancelled() {
            return Ok(None);
        }
        if let Some(next) = try_escape_step(current, line, signed_scale * mult, problem, cancelled)?
        {
            return Ok(Some(next));
        }
    }
    Ok(None)
}

fn try_escape_step(
    current: &NonlinearResult,
    line: EscapeLine<'_>,
    step: f64,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearResult>, SolveError> {
    let trial = step_along(&current.values, line.tangent, step, "escape trial")?;
    let next = run_iteration(&trial, problem, problem.options.solve, cancelled)?;
    let improved = next.termination == SolveTermination::Converged
        && preference_objective(&next.values, problem.preferences) < line.current_obj;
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
    let Some(s) = build_snapped_seed(current, problem) else {
        return Ok(None);
    };
    let snapped = iteration::run(
        &s.seed,
        problem.blocks,
        &s.combined,
        problem.options.solve,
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
    let opts = problem.options.solve;
    let verified = run_iteration(snapped_values, problem, opts, cancelled)?;
    let (_, hit) = preference_gap(
        &verified.values,
        problem.preferences,
        opts.relative_tolerance,
    );
    let reached = verified.termination == SolveTermination::Converged && hit;
    Ok(reached.then_some(verified))
}
