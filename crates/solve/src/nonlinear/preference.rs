// SPDX-License-Identifier: GPL-2.0-only
//! Preference minimization on the local manifold of authored constraints.
use super::{NonlinearResult, SolveError, SolveOptions, SolveTermination, iteration};
use crate::{
    linalg::{ColumnPivotedQr, DenseMatrix},
    residual::ResidualBlock,
};
use std::collections::BTreeSet;

/// Status of a soft preference, separate from satisfaction of authored constraints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreferenceTermination {
    Converged,
    /// The computed projected step was exactly zero despite a free linearized direction.
    /// This is not evidence of a minimum, or of a feasible nonlinear motion.
    ZeroProjectedStep,
    /// The solver found no numerical free direction; callers may also use this for blocked targets.
    /// This is not a proof that the nonlinear problem has no other solution.
    Unavailable,
    Stalled,
    IterationLimit,
    Cancelled,
    ConstraintFailed,
}

/// The accepted constraint solution and the separate preference status.
#[derive(Clone, Debug)]
pub struct PreferenceResult {
    pub solution: NonlinearResult,
    pub preference: PreferenceTermination,
}

#[derive(Clone, Copy)]
struct PreferenceProblem<'a> {
    blocks: &'a [ResidualBlock<'a>],
    constants: &'a [(usize, f64)],
    preferences: &'a [(usize, f64)],
    options: SolveOptions,
}

/// Solve constraints and move toward coordinate preferences without adding authored equations.
/// Example: `solve_with_preference(&values, &blocks, &[], &[(0, 1.0)], options, || false)?`.
pub fn solve_with_preference(
    values: &[f64],
    blocks: &[ResidualBlock<'_>],
    constants: &[(usize, f64)],
    preferences: &[(usize, f64)],
    options: SolveOptions,
    mut cancelled: impl FnMut() -> bool,
) -> Result<PreferenceResult, SolveError> {
    let problem = PreferenceProblem {
        blocks,
        constants,
        preferences,
        options,
    };
    solve_preference_problem(values, problem, &mut cancelled)
}

fn solve_preference_problem(
    values: &[f64],
    problem: PreferenceProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<PreferenceResult, SolveError> {
    validate_preferences(values.len(), problem.preferences)?;
    let solution = iteration::run(
        values,
        problem.blocks,
        problem.constants,
        problem.options,
        cancelled,
    )?;
    if solution.termination != SolveTermination::Converged {
        return Ok(unconverged_result(solution));
    }
    optimize(solution, problem, cancelled)
}

fn unconverged_result(solution: NonlinearResult) -> PreferenceResult {
    let preference = if solution.termination == SolveTermination::Cancelled {
        PreferenceTermination::Cancelled
    } else {
        PreferenceTermination::ConstraintFailed
    };
    PreferenceResult {
        solution,
        preference,
    }
}

fn validate_preferences(count: usize, preferences: &[(usize, f64)]) -> Result<(), SolveError> {
    let mut seen = BTreeSet::new();
    for &(index, target) in preferences {
        if index >= count || !target.is_finite() || !seen.insert(index) {
            return Err(SolveError::Options(format!(
                "preference ({index}, {target:?}): expected a unique in-range coordinate and finite target"
            )));
        }
    }
    Ok(())
}

enum StepOutcome {
    Continue(Box<NonlinearResult>),
    Stop(PreferenceTermination),
}

fn optimize(
    mut solution: NonlinearResult,
    problem: PreferenceProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<PreferenceResult, SolveError> {
    for step in 0..=problem.options.max_iterations {
        match optimize_step(&solution, step, problem, cancelled)? {
            StepOutcome::Continue(next) => solution = *next,
            StepOutcome::Stop(preference) => return Ok(preference_result(solution, preference)),
        }
    }
    Ok(preference_result(
        solution,
        PreferenceTermination::IterationLimit,
    ))
}

fn preference_result(
    solution: NonlinearResult,
    preference: PreferenceTermination,
) -> PreferenceResult {
    PreferenceResult {
        solution,
        preference,
    }
}

fn optimize_step(
    solution: &NonlinearResult,
    step: usize,
    problem: PreferenceProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<StepOutcome, SolveError> {
    if cancelled() {
        return Ok(StepOutcome::Stop(PreferenceTermination::Cancelled));
    }
    let tol = problem.options.relative_tolerance;
    let (pending, distance) = pending_preferences(&solution.values, problem.preferences, tol);
    if pending.is_empty() {
        return Ok(StepOutcome::Stop(PreferenceTermination::Converged));
    }
    if step == problem.options.max_iterations {
        return Ok(StepOutcome::Stop(PreferenceTermination::IterationLimit));
    }
    advance_preference(solution, &pending, distance, problem, cancelled)
}

fn advance_preference(
    solution: &NonlinearResult,
    pending: &[(usize, f64)],
    distance: f64,
    problem: PreferenceProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<StepOutcome, SolveError> {
    let tol = problem.options.rank_tolerance;
    let seed = match preference_seed(solution, problem.constants, pending, tol)? {
        PreferenceSeed::Values(seed) => seed,
        PreferenceSeed::ZeroStep { free_directions } => {
            return Ok(StepOutcome::Stop(zero_step_termination(free_directions)));
        }
    };
    run_preference_seed(&seed, distance, problem, cancelled)
}

fn run_preference_seed(
    seed: &[f64],
    distance: f64,
    problem: PreferenceProblem<'_>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<StepOutcome, SolveError> {
    let next = iteration::run(
        seed,
        problem.blocks,
        problem.constants,
        problem.options,
        cancelled,
    )?;
    Ok(evaluate_preference_next(next, distance, problem))
}

fn zero_step_termination(free_directions: usize) -> PreferenceTermination {
    if free_directions == 0 {
        PreferenceTermination::Unavailable
    } else {
        PreferenceTermination::ZeroProjectedStep
    }
}

fn evaluate_preference_next(
    next: NonlinearResult,
    distance: f64,
    problem: PreferenceProblem<'_>,
) -> StepOutcome {
    if next.termination == SolveTermination::Cancelled {
        return StepOutcome::Stop(PreferenceTermination::Cancelled);
    }
    let tol = problem.options.relative_tolerance;
    let (_, next_distance) = pending_preferences(&next.values, problem.preferences, tol);
    if next.termination != SolveTermination::Converged || next_distance >= distance {
        return StepOutcome::Stop(PreferenceTermination::Stalled);
    }
    StepOutcome::Continue(Box::new(next))
}

fn pending_preferences(
    values: &[f64],
    preferences: &[(usize, f64)],
    tolerance: f64,
) -> (Vec<(usize, f64)>, f64) {
    let mut pending = Vec::new();
    let mut distance = 0.0_f64;
    let mut incomplete = false;
    for &(index, target) in preferences {
        let difference = target - values[index];
        distance = distance.hypot(difference);
        let scale = target.abs().max(values[index].abs()).max(1.0);
        incomplete |= difference.abs() > tolerance * scale;
        pending.push((index, difference));
    }
    if !incomplete {
        pending.clear();
    }
    (pending, distance)
}

enum PreferenceSeed {
    Values(Vec<f64>),
    ZeroStep { free_directions: usize },
}

fn preference_seed(
    solution: &NonlinearResult,
    constants: &[(usize, f64)],
    pending: &[(usize, f64)],
    tolerance: f64,
) -> Result<PreferenceSeed, SolveError> {
    let n = solution.values.len();
    let qr = constraint_qr(solution, constants, tolerance)?;
    let motion = preference_motion(&qr, n, pending, tolerance)?;
    if motion.iter().all(|&value| value == 0.0) {
        return Ok(PreferenceSeed::ZeroStep {
            free_directions: n - qr.rank(),
        });
    }
    Ok(PreferenceSeed::Values(apply_motion(
        &solution.values,
        motion,
    )?))
}

fn apply_motion(values: &[f64], motion: Vec<f64>) -> Result<Vec<f64>, SolveError> {
    values
        .iter()
        .zip(motion)
        .map(|(&value, delta)| super::checked(value + delta, "preference seed"))
        .collect()
}

fn constraint_qr(
    solution: &NonlinearResult,
    constants: &[(usize, f64)],
    tolerance: f64,
) -> Result<ColumnPivotedQr, SolveError> {
    let n = solution.values.len();
    let constraints = scaled_constraint_rows(solution, constants, n);
    let matrix = DenseMatrix::new(n, constraints)?.transpose();
    Ok(ColumnPivotedQr::factor(&matrix, tolerance)?)
}

fn scaled_constraint_rows(
    solution: &NonlinearResult,
    constants: &[(usize, f64)],
    n: usize,
) -> Vec<Vec<f64>> {
    let mut constraints: Vec<Vec<f64>> = solution
        .evaluation
        .jacobian()
        .iter()
        .map(|row| crate::row_scaling::RowScale::new(row).row(row))
        .collect();
    for &(index, _) in constants {
        let mut row = vec![0.0; n];
        row[index] = 1.0;
        constraints.push(row);
    }
    constraints
}

fn preference_motion(
    qr: &ColumnPivotedQr,
    n: usize,
    pending: &[(usize, f64)],
    tolerance: f64,
) -> Result<Vec<f64>, SolveError> {
    let mut rows = vec![vec![0.0; pending.len()]; n];
    for (column, &(index, _)) in pending.iter().enumerate() {
        rows[index][column] = 1.0;
    }
    let targets: Vec<f64> = pending.iter().map(|&(_, difference)| difference).collect();
    Ok(qr.best_fit_free_motion(&DenseMatrix::new(pending.len(), rows)?, &targets, tolerance)?)
}
