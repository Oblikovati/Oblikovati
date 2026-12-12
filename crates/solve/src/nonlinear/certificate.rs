// SPDX-License-Identifier: GPL-2.0-only
//! Rank-aware constrained local-optimality certification (KKT + SOSC) for nonlinear preferences (#4171).

use super::{
    NonlinearResult, SolveError, SolveTermination,
    certificate_descent::{
        DescentStep, descend_to_stationary, try_exact_target_snap, try_negative_curvature_escape,
    },
    certificate_hessian::{min_eigenpair_jacobi, reduced_lagrangian_hessian},
    certificate_types::{
        DescentProblem, build_augmented_jacobian, check_domain_bounds, max_raw_residual,
        objective_gradient, preference_gap, validate_certificate_inputs,
    },
    iteration,
};
use crate::{
    linalg::{ColumnPivotedQr, DenseMatrix},
    residual::ResidualBlock,
};

pub use super::certificate_types::{
    CertificateOptions, NonlinearPreferenceCertificate, NonlinearPreferenceDecline,
    NonlinearPreferenceOutcome, PreferenceOptimumKind,
};

enum CertStep {
    Done(NonlinearPreferenceOutcome),
    Escaped(Box<NonlinearResult>),
}

struct KktEvidence {
    multipliers: Vec<f64>,
    kkt_res: f64,
}

struct CurvatureEval<'a> {
    basis: &'a [Vec<f64>],
    eigenvec: &'a [f64],
    dist: f64,
    kkt_res: f64,
    rank: usize,
    free: usize,
    min_eig: f64,
}

/// Solve and certify a constrained nonlinear preference optimum with KKT + SOSC evidence.
///
/// # Example
/// ```no_run
/// use oblikovati_solve::nonlinear::{CertificateOptions, certify_nonlinear_preference};
/// let outcome = certify_nonlinear_preference(
///     &[1.0, 0.0],
///     &[],
///     &[],
///     &[(0, 2.0)],
///     &[[-10.0, 10.0], [-10.0, 10.0]],
///     CertificateOptions::default(),
///     || false,
/// );
/// assert!(outcome.is_ok());
/// ```
pub fn certify_nonlinear_preference(
    initial: &[f64],
    blocks: &[ResidualBlock<'_>],
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    domain_bounds: &[[f64; 2]],
    options: CertificateOptions,
    mut cancelled: impl FnMut() -> bool,
) -> Result<NonlinearPreferenceOutcome, SolveError> {
    let problem = DescentProblem {
        blocks,
        constants,
        preferences,
        domain_bounds,
        options,
    };
    validate_certificate_inputs(initial, problem)?;
    let solution = iteration::run(initial, blocks, constants, options.solve, &mut cancelled)?;
    if let Some(decline) = check_feasible_termination(&solution) {
        return Ok(NonlinearPreferenceOutcome::Declined(decline));
    }
    run_escape_loop(solution, problem, &mut cancelled)
}

fn run_escape_loop(
    mut solution: NonlinearResult,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<NonlinearPreferenceOutcome, SolveError> {
    let max_escapes = problem.options.max_escape_restarts;
    for escape in 0..=max_escapes {
        match run_single_escape_attempt(solution, problem, escape < max_escapes, cancelled)? {
            CertStep::Done(outcome) => return Ok(outcome),
            CertStep::Escaped(next) => solution = *next,
        }
    }
    Ok(NonlinearPreferenceOutcome::Declined(
        NonlinearPreferenceDecline::NotConverged {
            kkt_residual: f64::INFINITY,
        },
    ))
}

fn run_single_escape_attempt(
    solution: NonlinearResult,
    problem: DescentProblem<'_>,
    allow_escape: bool,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<CertStep, SolveError> {
    match descend_to_stationary(solution, problem, cancelled)? {
        DescentStep::Reached(sol) => Ok(CertStep::Done(finalize_exact_target(sol, problem))),
        DescentStep::Declined(decline) => Ok(CertStep::Done(NonlinearPreferenceOutcome::Declined(
            decline,
        ))),
        DescentStep::Stationary(candidate) => {
            certify_or_escape(&candidate, problem, allow_escape, cancelled)
        }
    }
}

fn check_feasible_termination(solution: &NonlinearResult) -> Option<NonlinearPreferenceDecline> {
    match solution.termination {
        SolveTermination::Converged => None,
        SolveTermination::Cancelled => Some(NonlinearPreferenceDecline::Cancelled),
        _ => Some(NonlinearPreferenceDecline::ConstraintFailed),
    }
}

fn certify_or_escape(
    candidate: &NonlinearResult,
    problem: DescentProblem<'_>,
    allow_escape: bool,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<CertStep, SolveError> {
    if let Some(decline) = check_domain_bounds(&candidate.values, problem.domain_bounds) {
        return Ok(CertStep::Done(NonlinearPreferenceOutcome::Declined(
            decline,
        )));
    }
    let (qr, total_rows) = factor_augmented_jacobian(candidate, problem)?;
    if qr.rank() < total_rows {
        return Ok(CertStep::Done(singular_decline(total_rows, qr.rank())));
    }
    if let Some(exact) = try_certify_exact_target(candidate, problem, cancelled)? {
        return Ok(CertStep::Done(exact));
    }
    certify_kkt_and_sosc(candidate, &qr, total_rows, problem, allow_escape, cancelled)
}

fn factor_augmented_jacobian(
    candidate: &NonlinearResult,
    problem: DescentProblem<'_>,
) -> Result<(ColumnPivotedQr, usize), SolveError> {
    let n = candidate.values.len();
    let aug = build_augmented_jacobian(candidate, problem.constants);
    let total_rows = aug.len();
    let qr = ColumnPivotedQr::factor(
        &DenseMatrix::new(n, aug)?.transpose(),
        problem.options.solve.rank_tolerance,
    )?;
    Ok((qr, total_rows))
}

fn singular_decline(rows: usize, rank: usize) -> NonlinearPreferenceOutcome {
    NonlinearPreferenceOutcome::Declined(NonlinearPreferenceDecline::SingularConstraint {
        rows,
        rank,
    })
}

fn try_certify_exact_target(
    candidate: &NonlinearResult,
    problem: DescentProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<NonlinearPreferenceOutcome>, SolveError> {
    let tol = problem.options.solve.relative_tolerance;
    let (dist, reached) = preference_gap(&candidate.values, problem.preferences, tol);
    if reached {
        return Ok(Some(finalize_exact_target(candidate.clone(), problem)));
    }
    const EXACT_SNAP_GAP_WINDOW: f64 = 1e-3; // tol:numerical local preference gap window under which exact target snapping is attempted
    if dist < EXACT_SNAP_GAP_WINDOW
        && let Some(snapped) = try_exact_target_snap(candidate, problem, cancelled)?
    {
        return Ok(Some(finalize_exact_target(snapped, problem)));
    }
    Ok(None)
}

fn certify_kkt_and_sosc(
    candidate: &NonlinearResult,
    qr: &ColumnPivotedQr,
    total_rows: usize,
    problem: DescentProblem<'_>,
    allow_escape: bool,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<CertStep, SolveError> {
    if candidate.values.len() == qr.rank() {
        return Ok(CertStep::Done(NonlinearPreferenceOutcome::Declined(
            NonlinearPreferenceDecline::UnavailableCoordinate { free_directions: 0 },
        )));
    }
    let kkt = evaluate_kkt(candidate, qr, total_rows, problem)?;
    if kkt.kkt_res > problem.options.kkt_tolerance {
        return Ok(CertStep::Done(NonlinearPreferenceOutcome::Declined(
            NonlinearPreferenceDecline::NotConverged {
                kkt_residual: kkt.kkt_res,
            },
        )));
    }
    evaluate_and_classify_sosc(candidate, qr, &kkt, problem, allow_escape, cancelled)
}

fn evaluate_kkt(
    candidate: &NonlinearResult,
    qr: &ColumnPivotedQr,
    total_rows: usize,
    problem: DescentProblem<'_>,
) -> Result<KktEvidence, SolveError> {
    let grad = objective_gradient(&candidate.values, problem.preferences);
    let multipliers = if total_rows == 0 {
        Vec::new()
    } else {
        let neg_grad: Vec<f64> = grad.iter().map(|v| -v).collect();
        qr.least_squares(&neg_grad)?
    };
    let kkt_res = kkt_stationarity_residual(&grad, candidate, problem.constants, &multipliers);
    Ok(KktEvidence {
        multipliers,
        kkt_res,
    })
}

fn evaluate_and_classify_sosc(
    candidate: &NonlinearResult,
    qr: &ColumnPivotedQr,
    kkt: &KktEvidence,
    problem: DescentProblem<'_>,
    allow_escape: bool,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<CertStep, SolveError> {
    let basis = qr.nullspace_basis()?;
    let hz = compute_sosc_hessian(candidate, &kkt.multipliers, &basis, problem)?;
    let (min_eig, eigenvec) = min_eigenpair_jacobi(&hz)?;
    let eval = build_curvature_eval(
        candidate,
        qr,
        &basis,
        &eigenvec,
        kkt.kkt_res,
        min_eig,
        problem,
    );
    classify_curvature(candidate, problem, &eval, allow_escape, cancelled)
}

fn compute_sosc_hessian(
    candidate: &NonlinearResult,
    multipliers: &[f64],
    basis: &[Vec<f64>],
    problem: DescentProblem<'_>,
) -> Result<Vec<Vec<f64>>, SolveError> {
    let authored_rows = candidate.evaluation.jacobian().len();
    reduced_lagrangian_hessian(
        &candidate.values,
        problem.blocks,
        problem.preferences,
        &multipliers[..authored_rows],
        basis,
        problem.options.finite_diff_step,
    )
}

fn build_curvature_eval<'a>(
    candidate: &NonlinearResult,
    qr: &ColumnPivotedQr,
    basis: &'a [Vec<f64>],
    eigenvec: &'a [f64],
    kkt_res: f64,
    min_eig: f64,
    problem: DescentProblem<'_>,
) -> CurvatureEval<'a> {
    let tol = problem.options.solve.relative_tolerance;
    let (dist, _) = preference_gap(&candidate.values, problem.preferences, tol);
    CurvatureEval {
        basis,
        eigenvec,
        dist,
        kkt_res,
        rank: qr.rank(),
        free: candidate.values.len() - qr.rank(),
        min_eig,
    }
}

fn classify_curvature(
    candidate: &NonlinearResult,
    problem: DescentProblem<'_>,
    eval: &CurvatureEval<'_>,
    allow_escape: bool,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<CertStep, SolveError> {
    let curv_tol = problem.options.curvature_tolerance;
    if eval.min_eig > curv_tol {
        return Ok(CertStep::Done(build_local_minimum_outcome(
            candidate, problem, eval,
        )));
    }
    if eval.min_eig < -curv_tol {
        return handle_negative_curvature(candidate, problem, eval, allow_escape, cancelled);
    }
    Ok(CertStep::Done(NonlinearPreferenceOutcome::Declined(
        NonlinearPreferenceDecline::IndeterminateCurvature {
            min_eigenvalue: eval.min_eig,
        },
    )))
}

fn build_local_minimum_outcome(
    candidate: &NonlinearResult,
    problem: DescentProblem<'_>,
    eval: &CurvatureEval<'_>,
) -> NonlinearPreferenceOutcome {
    NonlinearPreferenceOutcome::Certified(Box::new(NonlinearPreferenceCertificate {
        kind: PreferenceOptimumKind::LocalStrictMinimum,
        values: candidate.values.clone(),
        residual_upper: max_raw_residual(candidate),
        preference_distance: eval.dist,
        kkt_residual: eval.kkt_res,
        min_reduced_hessian_eigenvalue: Some(eval.min_eig),
        constraint_rank: eval.rank,
        free_directions: eval.free,
        domain_bounds: problem.domain_bounds.to_vec(),
        solution: candidate.clone(),
    }))
}

fn handle_negative_curvature(
    candidate: &NonlinearResult,
    problem: DescentProblem<'_>,
    eval: &CurvatureEval<'_>,
    allow_escape: bool,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<CertStep, SolveError> {
    if allow_escape
        && let Some(escaped) = try_negative_curvature_escape(
            candidate,
            eval.basis,
            eval.eigenvec,
            eval.dist,
            problem,
            cancelled,
        )?
    {
        return Ok(CertStep::Escaped(Box::new(escaped)));
    }
    Ok(CertStep::Done(NonlinearPreferenceOutcome::Declined(
        NonlinearPreferenceDecline::NonMinimalStationary {
            min_eigenvalue: eval.min_eig,
        },
    )))
}

fn finalize_exact_target(
    solution: NonlinearResult,
    problem: DescentProblem<'_>,
) -> NonlinearPreferenceOutcome {
    if let Some(decline) = check_domain_bounds(&solution.values, problem.domain_bounds) {
        return NonlinearPreferenceOutcome::Declined(decline);
    }
    let (rank, total_rows) = augmented_jacobian_rank(&solution, problem);
    if rank < total_rows {
        return singular_decline(total_rows, rank);
    }
    build_exact_target_outcome(solution, problem, rank)
}

fn augmented_jacobian_rank(
    solution: &NonlinearResult,
    problem: DescentProblem<'_>,
) -> (usize, usize) {
    let n = solution.values.len();
    let aug = build_augmented_jacobian(solution, problem.constants);
    let total_rows = aug.len();
    let rank = DenseMatrix::new(n, aug)
        .and_then(|m| ColumnPivotedQr::factor(&m.transpose(), problem.options.solve.rank_tolerance))
        .map(|qr| qr.rank())
        .unwrap_or(0);
    (rank, total_rows)
}

fn build_exact_target_outcome(
    solution: NonlinearResult,
    problem: DescentProblem<'_>,
    rank: usize,
) -> NonlinearPreferenceOutcome {
    let n = solution.values.len();
    let (dist, _) = preference_gap(
        &solution.values,
        problem.preferences,
        problem.options.solve.relative_tolerance,
    );
    NonlinearPreferenceOutcome::Certified(Box::new(NonlinearPreferenceCertificate {
        kind: PreferenceOptimumKind::ExactFeasibleTarget,
        values: solution.values.clone(),
        residual_upper: max_raw_residual(&solution),
        preference_distance: dist,
        kkt_residual: dist,
        min_reduced_hessian_eigenvalue: None,
        constraint_rank: rank,
        free_directions: n.saturating_sub(rank),
        domain_bounds: problem.domain_bounds.to_vec(),
        solution,
    }))
}

fn kkt_stationarity_residual(
    grad: &[f64],
    solution: &NonlinearResult,
    constants: &[(usize, f64)],
    multipliers: &[f64],
) -> f64 {
    let aug = build_augmented_jacobian(solution, constants);
    let mut res = grad.to_vec();
    for (row, &lam) in aug.iter().zip(multipliers) {
        add_scaled_row(&mut res, row, lam);
    }
    res.into_iter().fold(0.0_f64, |m, v| m.max(v.abs()))
}

fn add_scaled_row(res: &mut [f64], row: &[f64], lam: f64) {
    for (r, &j) in res.iter_mut().zip(row) {
        *r += lam * j;
    }
}
