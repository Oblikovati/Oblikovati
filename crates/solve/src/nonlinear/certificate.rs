// SPDX-License-Identifier: GPL-2.0-only
//! Rank-aware constrained local-optimality certification (KKT + SOSC) for nonlinear preferences (#4171).

use super::{
    NonlinearResult, SolveError, SolveOptions, SolveTermination,
    certificate_descent::{
        DescentStep, descend_to_stationary, try_exact_target_snap, try_negative_curvature_escape,
        validate_certificate_inputs,
    },
    certificate_hessian::{min_eigenpair_jacobi, reduced_lagrangian_hessian},
    iteration,
};
use crate::{
    linalg::{ColumnPivotedQr, DenseMatrix},
    residual::ResidualBlock,
};

/// Policy for rank-aware nonlinear preference optimization and KKT/SOSC certification.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CertificateOptions {
    pub solve: SolveOptions,
    pub kkt_tolerance: f64,
    pub curvature_tolerance: f64,
    pub finite_diff_step: f64,
    pub max_escape_restarts: usize,
}

impl Default for CertificateOptions {
    fn default() -> Self {
        Self {
            solve: SolveOptions::default(),
            kkt_tolerance: 1e-7, // tol:numeric — KKT projected gradient stationarity floor.
            curvature_tolerance: 1e-7, // tol:numeric — strict positive-definite SOSC margin.
            finite_diff_step: 1e-6, // tol:numeric — central-difference step for exact AD Jacobians.
            max_escape_restarts: 8,
        }
    }
}

/// Kind of mathematical optimality certified for a constrained nonlinear preference solve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreferenceOptimumKind {
    /// Preference target reached within tolerance on the feasible manifold (`f(x*) = 0`).
    ExactFeasibleTarget,
    /// Strict local constrained minimum verified by LICQ, KKT stationarity, and `H_Z > 0`.
    /// This is local second-order evidence inside `domain_bounds`, not a global guarantee.
    LocalStrictMinimum,
}

/// Certified constrained nonlinear preference solution with explicit local KKT/SOSC evidence.
#[derive(Clone, Debug)]
pub struct NonlinearPreferenceCertificate {
    pub kind: PreferenceOptimumKind,
    pub values: Vec<f64>,
    pub residual_upper: f64,
    pub preference_distance: f64,
    pub kkt_residual: f64,
    pub min_reduced_hessian_eigenvalue: Option<f64>,
    pub constraint_rank: usize,
    pub free_directions: usize,
    pub domain_bounds: Vec<[f64; 2]>,
    pub solution: NonlinearResult,
}

/// Explicit named decline when nonlinear preference certification cannot guarantee a minimum.
#[derive(Clone, Debug, PartialEq)]
pub enum NonlinearPreferenceDecline {
    ConstraintFailed,
    SingularConstraint {
        rows: usize,
        rank: usize,
    },
    UnavailableCoordinate {
        free_directions: usize,
    },
    NonMinimalStationary {
        min_eigenvalue: f64,
    },
    IndeterminateCurvature {
        min_eigenvalue: f64,
    },
    OutsideDomain {
        index: usize,
        value: f64,
        domain: [f64; 2],
    },
    NotConverged {
        kkt_residual: f64,
    },
    Cancelled,
}

/// Outcome of rank-aware nonlinear preference optimization and KKT/SOSC certification.
#[derive(Clone, Debug)]
pub enum NonlinearPreferenceOutcome {
    Certified(Box<NonlinearPreferenceCertificate>),
    Declined(NonlinearPreferenceDecline),
}

enum CertStep {
    Done(NonlinearPreferenceOutcome),
    Escaped(Box<NonlinearResult>),
}

/// Solve and certify a constrained nonlinear preference optimum with KKT + SOSC evidence.
/// Example: `certify_nonlinear_preference(&x0, &blocks, &[], &[(0, -1.0)], &bounds, opts, || false)?`.
///
/// # Example
/// ```no_run
/// // let _ = certify_nonlinear_preference(/* ... */);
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
    validate_certificate_inputs(initial, constants, preferences, domain_bounds, options)?;
    let mut solution = iteration::run(initial, blocks, constants, options.solve, &mut cancelled)?;
    if let Some(decline) = check_feasible_termination(&solution) {
        return Ok(NonlinearPreferenceOutcome::Declined(decline));
    }
    for escape in 0..=options.max_escape_restarts {
        let stepped = descend_to_stationary(
            solution,
            blocks,
            constants,
            preferences,
            options,
            &mut cancelled,
        )?;
        let candidate = match stepped {
            DescentStep::Reached(sol) => {
                return Ok(finalize_exact_target(
                    sol,
                    constants,
                    preferences,
                    domain_bounds,
                    options,
                ));
            }
            DescentStep::Stationary(sol) => sol,
            DescentStep::Declined(decline) => {
                return Ok(NonlinearPreferenceOutcome::Declined(decline));
            }
        };
        match certify_or_escape(
            &candidate,
            blocks,
            constants,
            preferences,
            domain_bounds,
            options,
            escape < options.max_escape_restarts,
            &mut cancelled,
        )? {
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

fn check_feasible_termination(solution: &NonlinearResult) -> Option<NonlinearPreferenceDecline> {
    match solution.termination {
        SolveTermination::Converged => None,
        SolveTermination::Cancelled => Some(NonlinearPreferenceDecline::Cancelled),
        _ => Some(NonlinearPreferenceDecline::ConstraintFailed),
    }
}

#[allow(clippy::too_many_arguments)]
fn certify_or_escape(
    candidate: &NonlinearResult,
    blocks: &[ResidualBlock<'_>],
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    domain_bounds: &[[f64; 2]],
    options: CertificateOptions,
    allow_escape: bool,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<CertStep, SolveError> {
    if let Some(decline) = check_domain_bounds(&candidate.values, domain_bounds) {
        return Ok(CertStep::Done(NonlinearPreferenceOutcome::Declined(
            decline,
        )));
    }
    let n = candidate.values.len();
    let authored_rows = candidate.evaluation.jacobian().len();
    let aug = build_augmented_jacobian(candidate, constants);
    let total_rows = aug.len();
    let qr = ColumnPivotedQr::factor(
        &DenseMatrix::new(n, aug)?.transpose(),
        options.solve.rank_tolerance,
    )?;
    if qr.rank() < total_rows {
        return Ok(CertStep::Done(NonlinearPreferenceOutcome::Declined(
            NonlinearPreferenceDecline::SingularConstraint {
                rows: total_rows,
                rank: qr.rank(),
            },
        )));
    }
    let free = n - qr.rank();
    let (dist, reached) = preference_gap(
        &candidate.values,
        preferences,
        options.solve.relative_tolerance,
    );
    if reached {
        return Ok(CertStep::Done(finalize_exact_target(
            candidate.clone(),
            constants,
            preferences,
            domain_bounds,
            options,
        )));
    }
    const EXACT_SNAP_GAP_WINDOW: f64 = 1e-3; // tol:numerical local preference gap window under which exact target snapping is attempted
    if dist < EXACT_SNAP_GAP_WINDOW
        && let Some(snapped) = try_exact_target_snap(
            candidate,
            blocks,
            constants,
            preferences,
            options.solve,
            cancelled,
        )?
    {
        return Ok(CertStep::Done(finalize_exact_target(
            snapped,
            constants,
            preferences,
            domain_bounds,
            options,
        )));
    }
    if free == 0 {
        return Ok(CertStep::Done(NonlinearPreferenceOutcome::Declined(
            NonlinearPreferenceDecline::UnavailableCoordinate { free_directions: 0 },
        )));
    }
    let grad = objective_gradient(&candidate.values, preferences);
    let neg_grad: Vec<f64> = grad.iter().map(|v| -v).collect();
    let multipliers = if total_rows == 0 {
        Vec::new()
    } else {
        qr.least_squares(&neg_grad)?
    };
    let kkt_res = kkt_stationarity_residual(&grad, candidate, constants, &multipliers);
    if kkt_res > options.kkt_tolerance {
        return Ok(CertStep::Done(NonlinearPreferenceOutcome::Declined(
            NonlinearPreferenceDecline::NotConverged {
                kkt_residual: kkt_res,
            },
        )));
    }
    let basis = qr.nullspace_basis()?;
    let hz = reduced_lagrangian_hessian(
        &candidate.values,
        blocks,
        preferences,
        &multipliers[..authored_rows],
        &basis,
        options.finite_diff_step,
    )?;
    let (min_eig, eigenvec) = min_eigenpair_jacobi(&hz)?;
    classify_curvature(
        candidate,
        blocks,
        constants,
        preferences,
        domain_bounds,
        options,
        allow_escape,
        cancelled,
        &basis,
        &eigenvec,
        dist,
        kkt_res,
        qr.rank(),
        free,
        min_eig,
    )
}

#[allow(clippy::too_many_arguments)]
fn classify_curvature(
    candidate: &NonlinearResult,
    blocks: &[ResidualBlock<'_>],
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    domain_bounds: &[[f64; 2]],
    options: CertificateOptions,
    allow_escape: bool,
    cancelled: &mut impl FnMut() -> bool,
    basis: &[Vec<f64>],
    eigenvec: &[f64],
    dist: f64,
    kkt_res: f64,
    rank: usize,
    free: usize,
    min_eig: f64,
) -> Result<CertStep, SolveError> {
    if min_eig > options.curvature_tolerance {
        return Ok(CertStep::Done(NonlinearPreferenceOutcome::Certified(
            Box::new(NonlinearPreferenceCertificate {
                kind: PreferenceOptimumKind::LocalStrictMinimum,
                values: candidate.values.clone(),
                residual_upper: max_raw_residual(candidate),
                preference_distance: dist,
                kkt_residual: kkt_res,
                min_reduced_hessian_eigenvalue: Some(min_eig),
                constraint_rank: rank,
                free_directions: free,
                domain_bounds: domain_bounds.to_vec(),
                solution: candidate.clone(),
            }),
        )));
    }
    if min_eig < -options.curvature_tolerance {
        if allow_escape
            && let Some(escaped) = try_negative_curvature_escape(
                candidate,
                basis,
                eigenvec,
                dist,
                blocks,
                constants,
                preferences,
                options.solve,
                cancelled,
            )?
        {
            return Ok(CertStep::Escaped(Box::new(escaped)));
        }
        return Ok(CertStep::Done(NonlinearPreferenceOutcome::Declined(
            NonlinearPreferenceDecline::NonMinimalStationary {
                min_eigenvalue: min_eig,
            },
        )));
    }
    Ok(CertStep::Done(NonlinearPreferenceOutcome::Declined(
        NonlinearPreferenceDecline::IndeterminateCurvature {
            min_eigenvalue: min_eig,
        },
    )))
}

fn finalize_exact_target(
    solution: NonlinearResult,
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    domain_bounds: &[[f64; 2]],
    options: CertificateOptions,
) -> NonlinearPreferenceOutcome {
    if let Some(decline) = check_domain_bounds(&solution.values, domain_bounds) {
        return NonlinearPreferenceOutcome::Declined(decline);
    }
    let n = solution.values.len();
    let aug = build_augmented_jacobian(&solution, constants);
    let total_rows = aug.len();
    let rank = DenseMatrix::new(n, aug)
        .and_then(|m| ColumnPivotedQr::factor(&m.transpose(), options.solve.rank_tolerance))
        .map(|qr| qr.rank())
        .unwrap_or(0);
    if rank < total_rows {
        return NonlinearPreferenceOutcome::Declined(
            NonlinearPreferenceDecline::SingularConstraint {
                rows: total_rows,
                rank,
            },
        );
    }
    let (dist, _) = preference_gap(
        &solution.values,
        preferences,
        options.solve.relative_tolerance,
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
        domain_bounds: domain_bounds.to_vec(),
        solution,
    }))
}

pub(super) fn build_augmented_jacobian(
    solution: &NonlinearResult,
    constants: &[(usize, f64)],
) -> Vec<Vec<f64>> {
    let n = solution.values.len();
    let mut rows = solution.evaluation.jacobian().to_vec();
    for &(idx, _) in constants {
        let mut row = vec![0.0; n];
        row[idx] = 1.0;
        rows.push(row);
    }
    rows
}

pub(super) fn objective_gradient(values: &[f64], preferences: &[(usize, f64)]) -> Vec<f64> {
    let mut grad = vec![0.0; values.len()];
    for &(idx, target) in preferences {
        grad[idx] += values[idx] - target;
    }
    grad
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
        for (r, &j) in res.iter_mut().zip(row) {
            *r += lam * j;
        }
    }
    res.into_iter().fold(0.0_f64, |m, v| m.max(v.abs()))
}

pub(super) fn preference_gap(
    values: &[f64],
    preferences: &[(usize, f64)],
    tol: f64,
) -> (f64, bool) {
    let mut dist = 0.0_f64;
    let mut reached = true;
    for &(idx, target) in preferences {
        let diff = values[idx] - target;
        dist = dist.hypot(diff);
        let scale = target.abs().max(values[idx].abs()).max(1.0);
        if diff.abs() > tol * scale {
            reached = false;
        }
    }
    (dist, reached)
}

fn max_raw_residual(solution: &NonlinearResult) -> f64 {
    solution
        .evaluation
        .values()
        .iter()
        .fold(0.0_f64, |m, v| m.max(v.abs()))
}

fn check_domain_bounds(values: &[f64], bounds: &[[f64; 2]]) -> Option<NonlinearPreferenceDecline> {
    for (index, (&value, &domain)) in values.iter().zip(bounds).enumerate() {
        if !value.is_finite() || value < domain[0] || value > domain[1] {
            return Some(NonlinearPreferenceDecline::OutsideDomain {
                index,
                value,
                domain,
            });
        }
    }
    None
}
