// SPDX-License-Identifier: GPL-2.0-only

use super::{NonlinearResult, SolveError, SolveOptions, SolveTermination, metrics, step};
use crate::{
    diagnostics::analyze_structure,
    residual::{EvaluationError, ResidualBlock, ResidualEvaluation, evaluate_residuals},
};

struct Iterate {
    values: Vec<f64>,
    constants: std::collections::BTreeSet<usize>,
    evaluation: ResidualEvaluation,
    scaled: metrics::ScaledEvaluation,
    damping: f64,
    iterations: usize,
    trials: usize,
    rejected: Option<SolveError>,
}

pub(super) fn run(
    values: &[f64],
    blocks: &[ResidualBlock<'_>],
    constants: &[(usize, f64)],
    options: SolveOptions,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<NonlinearResult, SolveError> {
    validate_options(options)?;
    let (seeded, constants) = super::constants::seed(values, constants)?;
    let mut state = initial_state(&seeded, blocks)?;
    state.constants = constants;
    let termination = iterate(&mut state, blocks, options, cancelled)?;
    restore_unaccepted_seed(&mut state, values, blocks, termination)?;
    finish(state, options, termination, blocks)
}

fn restore_unaccepted_seed(
    state: &mut Iterate,
    values: &[f64],
    blocks: &[ResidualBlock<'_>],
    termination: SolveTermination,
) -> Result<(), SolveError> {
    if termination != SolveTermination::Cancelled
        || state.iterations != 0
        || state.constants.is_empty()
    {
        return Ok(());
    }
    let original = initial_state(values, blocks)?;
    state.values = original.values;
    state.evaluation = original.evaluation;
    state.scaled = original.scaled;
    Ok(())
}

fn initial_state(values: &[f64], blocks: &[ResidualBlock<'_>]) -> Result<Iterate, SolveError> {
    let evaluation = evaluate_residuals(values, blocks)?;
    let scaled = metrics::scale_evaluation(&evaluation, metrics::model_scale(values), blocks)?;
    Ok(Iterate {
        values: values.to_vec(),
        constants: Default::default(),
        evaluation,
        scaled,
        damping: step::INITIAL_DAMPING,
        iterations: 0,
        trials: 0,
        rejected: None,
    })
}

fn validate_options(options: SolveOptions) -> Result<(), SolveError> {
    if options.max_trial_steps == 0 {
        return Err(SolveError::Options(
            "max_trial_steps 0: expected at least one bounded trial".into(),
        ));
    }
    for (name, value) in [
        ("relative_tolerance", options.relative_tolerance),
        ("rank_tolerance", options.rank_tolerance),
    ] {
        validate_tolerance(name, value)?;
    }

    Ok(())
}

fn validate_tolerance(name: &str, value: f64) -> Result<(), SolveError> {
    if !value.is_finite() || value <= 0.0 || value >= 1.0 {
        return Err(SolveError::Options(format!(
            "{name} {value:?}: expected finite tolerance strictly between 0 and 1"
        )));
    }
    Ok(())
}

fn iterate(
    state: &mut Iterate,
    blocks: &[ResidualBlock<'_>],
    options: SolveOptions,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<SolveTermination, SolveError> {
    loop {
        if let Some(reason) = stop_reason(state, options, cancelled) {
            return Ok(reason);
        }
        if let Some(reason) = advance(state, blocks, options.max_trial_steps, cancelled)? {
            return Ok(reason);
        }
        state.iterations += 1;
    }
}

fn stop_reason(
    state: &Iterate,
    options: SolveOptions,
    cancelled: &mut impl FnMut() -> bool,
) -> Option<SolveTermination> {
    if cancelled() {
        return Some(SolveTermination::Cancelled);
    }
    if metrics::infinity_norm(&state.scaled.residuals) <= options.relative_tolerance {
        return Some(SolveTermination::Converged);
    }
    (state.iterations == options.max_iterations).then_some(SolveTermination::IterationLimit)
}

fn advance(
    state: &mut Iterate,
    blocks: &[ResidualBlock<'_>],
    limit: usize,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<Option<SolveTermination>, SolveError> {
    let mut growth = 2.0;
    for _ in 0..limit {
        if cancelled() {
            return Ok(Some(SolveTermination::Cancelled));
        }
        if state.damping >= step::MAX_DAMPING {
            break;
        }
        if try_damped_attempt(state, blocks, &mut growth)? {
            return Ok(None);
        }
    }
    Ok(Some(SolveTermination::Stalled))
}

fn try_damped_attempt(
    state: &mut Iterate,
    blocks: &[ResidualBlock<'_>],
    growth: &mut f64,
) -> Result<bool, SolveError> {
    state.trials += 1;
    if attempt(state, blocks)? {
        return Ok(true);
    }
    state.damping *= *growth;
    *growth *= 2.0;
    Ok(false)
}

fn attempt(state: &mut Iterate, blocks: &[ResidualBlock<'_>]) -> Result<bool, SolveError> {
    match evaluate_trial(state, blocks) {
        Ok(Some(trial)) => {
            state.values = trial.values;
            state.evaluation = trial.evaluation;
            state.scaled = trial.scaled;
            state.damping = trial.damping;
            Ok(true)
        }
        Ok(None) => Ok(false),
        Err(cause) if retryable(&cause) => {
            state.rejected = Some(cause);
            Ok(false)
        }
        Err(cause) => Err(cause),
    }
}

struct AcceptedTrial {
    values: Vec<f64>,
    evaluation: ResidualEvaluation,
    scaled: metrics::ScaledEvaluation,
    damping: f64,
}
fn evaluate_trial(
    state: &Iterate,
    blocks: &[ResidualBlock<'_>],
) -> Result<Option<AcceptedTrial>, SolveError> {
    let delta = step::damped_delta(
        &state.scaled,
        state.values.len(),
        state.damping,
        &state.constants,
    )?;
    let values = step::trial_values(&state.values, &delta, state.scaled.model_scale)?;
    let evaluation = evaluate_residuals(&values, blocks)?;
    let next = trial_residual_norm(state, &evaluation)?;
    if next >= metrics::norm(&state.scaled.residuals)? {
        return Ok(None);
    }
    accept_trial(state, values, evaluation, &delta, next, blocks).map(Some)
}

fn trial_residual_norm(
    state: &Iterate,
    evaluation: &ResidualEvaluation,
) -> Result<f64, SolveError> {
    // Compare both points with the SAME weights; moving derivatives cannot fake a decrease.
    let trial = metrics::scaled_residuals(
        evaluation,
        &state.scaled.weights,
        state.scaled.model_scale,
        &state.scaled.domains,
    )?;
    metrics::norm(&trial)
}

fn accept_trial(
    state: &Iterate,
    values: Vec<f64>,
    evaluation: ResidualEvaluation,
    delta: &[f64],
    next: f64,
    blocks: &[ResidualBlock<'_>],
) -> Result<AcceptedTrial, SolveError> {
    let damping = step::accepted_damping(&state.scaled, delta, next, state.damping)?;
    let scaled = metrics::scale_evaluation(&evaluation, state.scaled.model_scale, blocks)?;
    Ok(AcceptedTrial {
        values,
        evaluation,
        scaled,
        damping,
    })
}

fn retryable(cause: &SolveError) -> bool {
    matches!(
        cause,
        SolveError::Arithmetic(_)
            | SolveError::LinearAlgebra(_)
            | SolveError::Evaluation(EvaluationError::Source { .. } | EvaluationError::Input(_))
    )
}

struct ResultDiagnostics {
    structure: crate::diagnostics::ConstraintStructure,
    relative_residual: f64,
    residual_evidence: super::ResidualEvidence,
    residual_units: Vec<crate::residual::ResidualValueUnit>,
    conflicts: Vec<usize>,
}

fn collect_diagnostics(
    state: &Iterate,
    options: SolveOptions,
    blocks: &[ResidualBlock<'_>],
) -> Result<ResultDiagnostics, SolveError> {
    let residuals = &state.scaled.residuals;
    Ok(ResultDiagnostics {
        structure: analyze_structure(&state.evaluation, options.rank_tolerance)?,
        relative_residual: metrics::infinity_norm(residuals),
        residual_evidence: metrics::residual_evidence(&state.evaluation, &state.scaled.domains),
        residual_units: metrics::equation_units(&state.evaluation, blocks),
        conflicts: metrics::conflicts(&state.evaluation, residuals, options.relative_tolerance),
    })
}

fn finish(
    state: Iterate,
    options: SolveOptions,
    termination: SolveTermination,
    blocks: &[ResidualBlock<'_>],
) -> Result<NonlinearResult, SolveError> {
    let diag = collect_diagnostics(&state, options, blocks)?;
    Ok(diag.into_result(state, termination))
}

impl ResultDiagnostics {
    fn into_result(self, state: Iterate, termination: SolveTermination) -> NonlinearResult {
        NonlinearResult {
            values: state.values,
            evaluation: state.evaluation,
            structure: self.structure,
            termination,
            iterations: state.iterations,
            trial_steps: state.trials,
            relative_residual: self.relative_residual,
            residual_evidence: self.residual_evidence,
            residual_domains: state.scaled.domains,
            residual_units: self.residual_units,
            conflicts: self.conflicts,
            rejected_trial: state.rejected,
        }
    }
}
