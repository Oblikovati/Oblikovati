// SPDX-License-Identifier: GPL-2.0-only
//! Incremental checkpointed part replay skipping unchanged prefixes and independent features (#4210).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureProgramError, PartReplayCheckpoints,
    body_dependencies,
    checkpoints::copy_state,
    evaluate::require_replay_current,
    incremental_dirty::{apply_feature_delta, can_carry_forward, compute_dirty_features},
};
use crate::{
    document_sketch::DocumentSketches,
    feature::{
        FeatureId, FeatureReplayController, FeatureReplayRange, FeatureReplayStep, FeatureSequence,
    },
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};
use std::{borrow::Cow, collections::BTreeSet, sync::Arc};

/// Result of an incremental replay against retained checkpoints.
pub struct IncrementalPartReplay<Body, Failure> {
    pub checkpoints: PartReplayCheckpoints<Body, Failure>,
    pub sketches: DocumentSketches,
    pub evaluated_features: usize,
}

type EvalState = PartFeatureEvaluation<NamedSolid, EvaluationFailure>;
type EvalCtrl<'a> = FeatureReplayController<
    'a,
    PartFeatureDefinition,
    super::PartFeatureFailure<EvaluationFailure>,
>;
type IncReplay = IncrementalPartReplay<NamedSolid, EvaluationFailure>;

struct IncrementalHooks<E, C, R> {
    options: Option<crate::eval_source::SketchSolveLimits>,
    cancelled: C,
    rebind: R,
    map_prog: fn(PartFeatureProgramError) -> E,
}

struct LoopSequences<'a> {
    prev: &'a FeatureSequence<PartFeatureDefinition>,
    curr: &'a FeatureSequence<PartFeatureDefinition>,
    dirty: Option<&'a BTreeSet<FeatureId>>,
    start: usize,
}

struct LoopState<'a, 's, 'c, 'k> {
    eval: &'a mut EvalState,
    ctrl: &'a mut EvalCtrl<'s>,
    working: &'a mut Cow<'c, DocumentSnapshot>,
    backend: &'a mut PartKernelEvaluator<'k>,
}

impl PartReplayCheckpoints<NamedSolid, EvaluationFailure> {
    /// Incrementally replay `candidate` reusing unchanged prefix checkpoints and independent features.
    /// Example: `previous.replay_incremental(&snapshot, &mut backend, options, || cancelled)?`.
    pub fn replay_incremental(
        &self,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: impl FnMut() -> bool,
    ) -> Result<IncReplay, PartFeatureProgramError> {
        let hooks = IncrementalHooks {
            options,
            cancelled,
            rebind: |body: &NamedSolid| Ok(body.clone()),
            map_prog: |err| err,
        };
        self.replay_incremental_inner(candidate, backend, hooks)
    }

    /// Incrementally replay `candidate` while lazily rebinding only active or carried-forward bodies.
    /// Example: `previous.replay_incremental_rebound(&snapshot, &mut backend, options, || false, |b| b.rebind_scope(history, guid))?`.
    pub fn replay_incremental_rebound(
        &self,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: impl FnMut() -> bool,
        rebind: impl FnMut(&NamedSolid) -> Result<NamedSolid, String>,
    ) -> Result<IncReplay, String> {
        let hooks = IncrementalHooks {
            options,
            cancelled,
            rebind,
            map_prog: |e| e.to_string(),
        };
        self.replay_incremental_inner(candidate, backend, hooks)
    }

    #[allow(clippy::arc_with_non_send_sync)]
    fn replay_incremental_inner<E, C, R>(
        &self,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        mut hooks: IncrementalHooks<E, C, R>,
    ) -> Result<IncReplay, E>
    where
        C: FnMut() -> bool,
        R: FnMut(&NamedSolid) -> Result<NamedSolid, E>,
    {
        let Some(source) = self.result().source.as_deref() else {
            return full_checkpointed(candidate, backend, hooks.options, hooks.cancelled)
                .map_err(hooks.map_prog);
        };
        match source.part_replay_change(candidate) {
            None => carry_forward_unchanged(self, candidate, backend, &mut hooks),
            Some(r) if r.start == r.end && r.end == self.result().health().len() => {
                carry_forward_unchanged(self, candidate, backend, &mut hooks)
            }
            Some(r) if r.start >= self.states.len() => {
                full_checkpointed(candidate, backend, hooks.options, hooks.cancelled)
                    .map_err(hooks.map_prog)
            }
            Some(range) => self.replay_changed_range(source, candidate, range, backend, &mut hooks),
        }
    }

    #[allow(clippy::arc_with_non_send_sync)]
    fn replay_changed_range<E, C, R>(
        &self,
        source: &DocumentSnapshot,
        candidate: &DocumentSnapshot,
        range: FeatureReplayRange,
        backend: &mut PartKernelEvaluator<'_>,
        hooks: &mut IncrementalHooks<E, C, R>,
    ) -> Result<IncReplay, E>
    where
        C: FnMut() -> bool,
        R: FnMut(&NamedSolid) -> Result<NamedSolid, E>,
    {
        let seq = body_dependencies::with_replacement_reads(candidate.effective_work_geometry())
            .map_err(hooks.map_prog)?;
        let prev = source.effective_work_geometry();
        let dirty = compute_dirty_features(source, candidate, &prev, &seq, range.start);
        let mut states = self.states[..=range.start].to_vec();
        let mut eval = self.states[range.start].try_map_bodies(|_, b| (hooks.rebind)(b))?;
        let mut ctrl = new_inc_controller(&seq, range, &eval, candidate, hooks.map_prog)?;
        let mut working = Cow::Borrowed(candidate);
        let seqs = LoopSequences {
            prev: &prev,
            curr: &seq,
            dirty: dirty.as_ref(),
            start: range.start,
        };
        let count = {
            let mut st = LoopState {
                eval: &mut eval,
                ctrl: &mut ctrl,
                working: &mut working,
                backend,
            };
            self.run_incremental_loop(
                &seqs,
                &mut st,
                &mut states,
                &Arc::new(candidate.clone()),
                hooks,
            )?
        };
        finish_changed_range(
            candidate, working, eval, ctrl, states, backend, hooks, count,
        )
    }

    #[allow(clippy::arc_with_non_send_sync)]
    fn run_incremental_loop<E, C, R>(
        &self,
        seqs: &LoopSequences<'_>,
        state: &mut LoopState<'_, '_, '_, '_>,
        states: &mut Vec<Arc<EvalState>>,
        snap_arc: &Arc<DocumentSnapshot>,
        hooks: &mut IncrementalHooks<E, C, R>,
    ) -> Result<usize, E>
    where
        C: FnMut() -> bool,
        R: FnMut(&NamedSolid) -> Result<NamedSolid, E>,
    {
        let (mut count, mut idx) = (0usize, seqs.start);
        while let Some(step) = next_inc_step(state.ctrl, hooks)? {
            if let FeatureReplayStep::Evaluate(id) = step {
                let carry = can_carry_forward(self, seqs.prev, seqs.curr, seqs.dirty, (idx, id));
                count += self.process_evaluate_step((id, idx, carry), state, hooks)?;
            }
            states.push(Arc::new(copy_state(
                state.eval,
                state.ctrl.records(),
                snap_arc,
            )));
            idx += 1;
        }
        Ok(count)
    }

    fn process_evaluate_step<E, C, R>(
        &self,
        (id, idx, can_carry): (FeatureId, usize, bool),
        state: &mut LoopState<'_, '_, '_, '_>,
        hooks: &mut IncrementalHooks<E, C, R>,
    ) -> Result<usize, E>
    where
        C: FnMut() -> bool,
        R: FnMut(&NamedSolid) -> Result<NamedSolid, E>,
    {
        if can_carry {
            apply_feature_delta(
                state.eval,
                &self.states[idx],
                &self.states[idx + 1],
                id,
                &mut hooks.rebind,
            )?;
            record_inc_result(state.ctrl, id, Ok(()), hooks.map_prog)?;
            return Ok(0);
        }
        self.evaluate_dirty_step(id, state, hooks)
    }

    fn evaluate_dirty_step<E, C, R>(
        &self,
        id: FeatureId,
        state: &mut LoopState<'_, '_, '_, '_>,
        hooks: &mut IncrementalHooks<E, C, R>,
    ) -> Result<usize, E>
    where
        C: FnMut() -> bool,
        R: FnMut(&NamedSolid) -> Result<NamedSolid, E>,
    {
        state
            .eval
            .refresh_sketch_references(state.working, state.backend);
        if let Some(opts) = hooks.options {
            let count = state.ctrl.records().len();
            state
                .eval
                .solve_feature_sketch(state.working, id, opts, count, &mut hooks.cancelled)
                .map_err(hooks.map_prog)?;
        }
        let outcome = state
            .eval
            .evaluate_entry_timed(state.working, state.backend, id);
        record_inc_result(state.ctrl, id, outcome, hooks.map_prog)?;
        Ok(1)
    }
}

#[allow(clippy::too_many_arguments)]
fn finish_changed_range<E, C: FnMut() -> bool, R>(
    candidate: &DocumentSnapshot,
    working: Cow<'_, DocumentSnapshot>,
    mut eval: EvalState,
    ctrl: EvalCtrl<'_>,
    states: Vec<Arc<EvalState>>,
    backend: &PartKernelEvaluator<'_>,
    hooks: &mut IncrementalHooks<E, C, R>,
    count: usize,
) -> Result<IncReplay, E> {
    eval.refresh_sketch_references(&working, backend);
    eval.health = ctrl
        .finish()
        .map_err(|e| (hooks.map_prog)(PartFeatureProgramError::Reads(e)))?;
    let tail = (hooks.options, &mut hooks.cancelled, count);
    finalize_incremental(candidate, working, eval, states, tail).map_err(hooks.map_prog)
}

fn new_inc_controller<'a, E>(
    seq: &'a FeatureSequence<PartFeatureDefinition>,
    range: FeatureReplayRange,
    eval: &EvalState,
    candidate: &'a DocumentSnapshot,
    map_prog: fn(PartFeatureProgramError) -> E,
) -> Result<EvalCtrl<'a>, E> {
    FeatureReplayController::new_with_parameters(
        seq,
        range,
        eval.health.clone(),
        &candidate.parameters,
    )
    .map_err(|e| map_prog(PartFeatureProgramError::Reads(e)))
}

fn next_inc_step<E, C: FnMut() -> bool, R>(
    ctrl: &mut EvalCtrl<'_>,
    hooks: &mut IncrementalHooks<E, C, R>,
) -> Result<Option<FeatureReplayStep>, E> {
    require_replay_current((hooks.cancelled)(), ctrl.records().len()).map_err(hooks.map_prog)?;
    ctrl.advance()
        .map_err(|e| (hooks.map_prog)(PartFeatureProgramError::Reads(e)))
}

fn record_inc_result<E>(
    ctrl: &mut EvalCtrl<'_>,
    id: FeatureId,
    outcome: Result<(), super::PartFeatureFailure<EvaluationFailure>>,
    map_prog: fn(PartFeatureProgramError) -> E,
) -> Result<(), E> {
    ctrl.record_result(id, outcome)
        .map_err(|e| map_prog(PartFeatureProgramError::Reads(e)))
}

fn full_checkpointed(
    candidate: &DocumentSnapshot,
    backend: &mut PartKernelEvaluator<'_>,
    options: Option<crate::eval_source::SketchSolveLimits>,
    cancelled: impl FnMut() -> bool,
) -> Result<IncReplay, PartFeatureProgramError> {
    let (checkpoints, sketches) = match options {
        Some(opts) => {
            candidate.recompute_part_with_checkpoints_cancellable(backend, opts, cancelled)?
        }
        None => (
            candidate.evaluate_part_with_checkpoints_cancellable(backend, cancelled)?,
            candidate.sketches.clone(),
        ),
    };
    let evaluated_features = checkpoints.result().health().len();
    Ok(IncrementalPartReplay {
        checkpoints,
        sketches,
        evaluated_features,
    })
}

fn carry_forward_unchanged<E, C, R>(
    previous: &PartReplayCheckpoints<NamedSolid, EvaluationFailure>,
    candidate: &DocumentSnapshot,
    backend: &PartKernelEvaluator<'_>,
    hooks: &mut IncrementalHooks<E, C, R>,
) -> Result<IncReplay, E>
where
    C: FnMut() -> bool,
    R: FnMut(&NamedSolid) -> Result<NamedSolid, E>,
{
    let states = previous.states.clone();
    let mut eval = previous
        .result()
        .try_map_bodies(|_, body| (hooks.rebind)(body))?;
    eval.refresh_sketch_references(candidate, backend);
    let tail = (hooks.options, &mut hooks.cancelled, 0);
    finalize_incremental(candidate, Cow::Borrowed(candidate), eval, states, tail)
        .map_err(hooks.map_prog)
}

fn finalize_incremental<Body: Clone, Failure: Clone>(
    candidate: &DocumentSnapshot,
    mut working: Cow<'_, DocumentSnapshot>,
    mut eval: PartFeatureEvaluation<Body, Failure>,
    mut states: Vec<Arc<PartFeatureEvaluation<Body, Failure>>>,
    (options, cancelled, evaluated_features): (
        Option<crate::eval_source::SketchSolveLimits>,
        &mut impl FnMut() -> bool,
        usize,
    ),
) -> Result<IncrementalPartReplay<Body, Failure>, PartFeatureProgramError> {
    if let Some(opts) = options {
        solve_pending_incremental_sketches(&mut working, &eval, opts, cancelled)?;
    }
    bind_incremental_sources(candidate, &working, &mut eval);
    if let Some(last) = states.last_mut() {
        *last = Arc::new(eval);
    }
    Ok(IncrementalPartReplay {
        checkpoints: PartReplayCheckpoints { states },
        sketches: working.into_owned().sketches,
        evaluated_features,
    })
}

fn solve_pending_incremental_sketches<Body, Failure>(
    working: &mut Cow<'_, DocumentSnapshot>,
    eval: &PartFeatureEvaluation<Body, Failure>,
    opts: crate::eval_source::SketchSolveLimits,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<(), PartFeatureProgramError> {
    let owned = working.to_mut();
    let solved =
        owned.solve_pending_document_sketches_with_datums(opts, &mut *cancelled, &eval.datums);
    require_replay_current(solved.report.cancelled || cancelled(), eval.health.len())?;
    owned.sketches = solved.candidate;
    Ok(())
}

fn bind_incremental_sources<Body, Failure>(
    candidate: &DocumentSnapshot,
    working: &DocumentSnapshot,
    eval: &mut PartFeatureEvaluation<Body, Failure>,
) {
    let output = Arc::new(working.clone());
    let input = if candidate.sketches.same_recipe(&working.sketches) {
        Arc::clone(&output)
    } else {
        Arc::new(candidate.clone())
    };
    eval.datums.bind_part_sources(input, Arc::clone(&output));
    eval.source = Some(output);
}
