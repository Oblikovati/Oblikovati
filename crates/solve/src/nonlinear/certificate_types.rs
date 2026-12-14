// SPDX-License-Identifier: GPL-2.0-only
//! Public types, problem descriptor, and input validation for KKT/SOSC preference certification (#4171).

use super::{NonlinearResult, SolveError, SolveOptions};
use crate::residual::ResidualBlock;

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

#[derive(Clone, Copy)]
pub(super) struct DescentProblem<'a> {
    pub(super) blocks: &'a [ResidualBlock<'a>],
    pub(super) constants: &'a [(usize, f64)],
    pub(super) preferences: &'a [(usize, f64)],
    pub(super) domain_bounds: &'a [[f64; 2]],
    pub(super) options: CertificateOptions,
}

pub(super) fn validate_certificate_inputs(
    initial: &[f64],
    problem: DescentProblem<'_>,
) -> Result<(), SolveError> {
    validate_domain_bounds(initial.len(), problem.domain_bounds)?;
    validate_preferences(initial.len(), problem.preferences)?;
    validate_constants(initial.len(), problem.constants)?;
    validate_certificate_options(problem.options)
}

fn validate_domain_bounds(var_count: usize, bounds: &[[f64; 2]]) -> Result<(), SolveError> {
    if bounds.len() != var_count {
        return Err(SolveError::Options(format!(
            "domain bounds len {}: expected {var_count} variables",
            bounds.len()
        )));
    }
    for (idx, &[lo, hi]) in bounds.iter().enumerate() {
        if !lo.is_finite() || !hi.is_finite() || lo > hi {
            return Err(SolveError::Options(format!(
                "domain bound {idx} [{lo:?}, {hi:?}]: expected finite ordered interval"
            )));
        }
    }
    Ok(())
}

fn validate_preferences(var_count: usize, preferences: &[(usize, f64)]) -> Result<(), SolveError> {
    let mut seen = std::collections::BTreeSet::new();
    for &(idx, target) in preferences {
        if idx >= var_count || !target.is_finite() || !seen.insert(idx) {
            return Err(SolveError::Options(format!(
                "preference ({idx}, {target:?}): expected unique in-range coordinate and finite target"
            )));
        }
    }
    Ok(())
}

fn validate_constants(var_count: usize, constants: &[(usize, f64)]) -> Result<(), SolveError> {
    for &(idx, val) in constants {
        if idx >= var_count || !val.is_finite() {
            return Err(SolveError::Options(format!(
                "constant ({idx}, {val:?}): expected in-range coordinate and finite value"
            )));
        }
    }
    Ok(())
}

fn validate_certificate_options(options: CertificateOptions) -> Result<(), SolveError> {
    let valid = [
        options.kkt_tolerance,
        options.curvature_tolerance,
        options.finite_diff_step,
    ]
    .into_iter()
    .all(|v| v.is_finite() && v > 0.0);
    if !valid {
        return Err(SolveError::Options(
            "certificate tolerances and finite_diff_step: expected finite positive values".into(),
        ));
    }
    Ok(())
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

pub(super) fn preference_objective(values: &[f64], preferences: &[(usize, f64)]) -> f64 {
    preferences
        .iter()
        .map(|&(idx, target)| {
            let d = values[idx] - target;
            0.5 * d * d
        })
        .sum()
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

pub(super) fn max_raw_residual(solution: &NonlinearResult) -> f64 {
    solution
        .evaluation
        .values()
        .iter()
        .fold(0.0_f64, |m, v| m.max(v.abs()))
}

pub(super) fn check_domain_bounds(
    values: &[f64],
    bounds: &[[f64; 2]],
) -> Option<NonlinearPreferenceDecline> {
    values
        .iter()
        .zip(bounds)
        .enumerate()
        .find(|&(_, (&value, &domain))| {
            !value.is_finite() || value < domain[0] || value > domain[1]
        })
        .map(
            |(index, (&value, &domain))| NonlinearPreferenceDecline::OutsideDomain {
                index,
                value,
                domain,
            },
        )
}
