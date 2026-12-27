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

impl<'a, 's, 'c, 'k> LoopState<'a, 's, 'c, 'k> {
    fn new(
        eval: &'a mut EvalState,
        ctrl: &'a mut EvalCtrl<'s>,
        working: &'a mut Cow<'c, DocumentSnapshot>,
        backend: &'a mut PartKernelEvaluator<'k>,
    ) -> Self {
        Self {
            eval,
            ctrl,
            working,
            backend,
        }
    }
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
        self.dispatch_incremental_change(source, candidate, backend, &mut hooks)
    }

    #[allow(clippy::arc_with_non_send_sync)]
    fn dispatch_incremental_change<E, C: FnMut() -> bool, R: RebindFn<E>>(
        &self,
        source: &DocumentSnapshot,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        hooks: &mut IncrementalHooks<E, C, R>,
    ) -> Result<IncReplay, E> {
        match source.part_replay_change(candidate) {
            None => carry_forward_unchanged(self, candidate, backend, hooks),
            Some(r) if r.start == r.end && r.end == self.result().health().len() => {
                carry_forward_unchanged(self, candidate, backend, hooks)
            }
            Some(r) if r.start >= self.states.len() => {
                full_checkpointed(candidate, backend, hooks.options, &mut hooks.cancelled)
                    .map_err(hooks.map_prog)
            }
            Some(range) => self.replay_changed_range(source, candidate, range, backend, hooks),
        }
    }

    #[allow(clippy::arc_with_non_send_sync)]
    fn replay_changed_range<E, C: FnMut() -> bool, R: RebindFn<E>>(
        &self,
        source: &DocumentSnapshot,
        candidate: &DocumentSnapshot,
        range: FeatureReplayRange,
        backend: &mut PartKernelEvaluator<'_>,
        hooks: &mut IncrementalHooks<E, C, R>,
    ) -> Result<IncReplay, E> {
        let (prev, seq, dirty) =
            prepare_incremental_sequences(source, candidate, range.start, hooks.map_prog)?;
        let (mut states, mut eval) = self.init_range_eval(range.start, &mut hooks.rebind)?;
        let mut ctrl = new_inc_controller(&seq, range, &eval, candidate, hooks.map_prog)?;
        let mut working = Cow::Borrowed(candidate);
        let seqs = loop_sequences(&prev, &seq, dirty.as_ref(), range.start);
        let mut loop_state = LoopState::new(&mut eval, &mut ctrl, &mut working, backend);
        let count =
            self.run_loop_for_range(&seqs, &mut loop_state, &mut states, candidate, hooks)?;
        let out = ChangedRangeOutput::new(working, eval, ctrl, states, count);
        finish_changed_range(candidate, out, backend, hooks)
    }

    #[allow(clippy::arc_with_non_send_sync)]
    fn init_range_eval<E, R: RebindFn<E>>(
        &self,
        start: usize,
        rebind: &mut R,
    ) -> Result<(Vec<Arc<EvalState>>, EvalState), E> {
        let states = self.states[..=start].to_vec();
        let eval = self.states[start].try_map_bodies(|_, b| rebind(b))?;
        Ok((states, eval))
    }

    #[allow(clippy::arc_with_non_send_sync)]
    fn run_loop_for_range<E, C: FnMut() -> bool, R: RebindFn<E>>(
        &self,
        seqs: &LoopSequences<'_>,
        state: &mut LoopState<'_, '_, '_, '_>,
        states: &mut Vec<Arc<EvalState>>,
        candidate: &DocumentSnapshot,
        hooks: &mut IncrementalHooks<E, C, R>,
    ) -> Result<usize, E> {
        let snap_arc = Arc::new(candidate.clone());
        self.run_incremental_loop(seqs, state, states, &snap_arc, hooks)
    }

    #[allow(clippy::arc_with_non_send_sync)]
    fn run_incremental_loop<E, C: FnMut() -> bool, R: RebindFn<E>>(
        &self,
        seqs: &LoopSequences<'_>,
        state: &mut LoopState<'_, '_, '_, '_>,
        states: &mut Vec<Arc<EvalState>>,
        snap_arc: &Arc<DocumentSnapshot>,
        hooks: &mut IncrementalHooks<E, C, R>,
    ) -> Result<usize, E> {
        let (mut count, mut idx) = (0usize, seqs.start);
        while let Some(step) = next_inc_step(state.ctrl, hooks)? {
            if let FeatureReplayStep::Evaluate(id) = step {
                let carry = can_carry_forward(self, seqs.prev, seqs.curr, seqs.dirty, (idx, id));
                count += self.process_evaluate_step((id, idx, carry), state, hooks)?;
            }
            let copied = copy_state(state.eval, state.ctrl.records(), snap_arc);
            states.push(Arc::new(copied));
            idx += 1;
        }
        Ok(count)
    }

    fn process_evaluate_step<E, C: FnMut() -> bool, R: RebindFn<E>>(
        &self,
        (id, idx, can_carry): (FeatureId, usize, bool),
        state: &mut LoopState<'_, '_, '_, '_>,
        hooks: &mut IncrementalHooks<E, C, R>,
    ) -> Result<usize, E> {
        if !can_carry {
            return self.evaluate_dirty_step(id, state, hooks);
        }
        let (prev_s, next_s) = (&self.states[idx], &self.states[idx + 1]);
        apply_feature_delta(state.eval, prev_s, next_s, id, &mut hooks.rebind)?;
        record_inc_result(state.ctrl, id, Ok(()), hooks.map_prog)?;
        Ok(0)
    }

    fn evaluate_dirty_step<E, C: FnMut() -> bool, R: RebindFn<E>>(
        &self,
        id: FeatureId,
        state: &mut LoopState<'_, '_, '_, '_>,
        hooks: &mut IncrementalHooks<E, C, R>,
    ) -> Result<usize, E> {
        state
            .eval
            .refresh_sketch_references(state.working, state.backend);
        solve_dirty_sketch(id, state, hooks)?;
        let out = state
            .eval
            .evaluate_entry_timed(state.working, state.backend, id);
        record_inc_result(state.ctrl, id, out, hooks.map_prog)?;
        Ok(1)
    }
}

fn solve_dirty_sketch<E, C: FnMut() -> bool, R>(
    id: FeatureId,
    state: &mut LoopState<'_, '_, '_, '_>,
    hooks: &mut IncrementalHooks<E, C, R>,
) -> Result<(), E> {
    let Some(opts) = hooks.options else {
        return Ok(());
    };
    let n = state.ctrl.records().len();
    state
        .eval
        .solve_feature_sketch(state.working, id, opts, n, &mut hooks.cancelled)
        .map_err(hooks.map_prog)
}

trait RebindFn<E>: FnMut(&NamedSolid) -> Result<NamedSolid, E> {}
impl<E, F: FnMut(&NamedSolid) -> Result<NamedSolid, E>> RebindFn<E> for F {}

type IncSeqs = (
    FeatureSequence<PartFeatureDefinition>,
    FeatureSequence<PartFeatureDefinition>,
    Option<BTreeSet<FeatureId>>,
);

fn loop_sequences<'a>(
    prev: &'a FeatureSequence<PartFeatureDefinition>,
    curr: &'a FeatureSequence<PartFeatureDefinition>,
    dirty: Option<&'a BTreeSet<FeatureId>>,
    start: usize,
) -> LoopSequences<'a> {
    LoopSequences {
        prev,
        curr,
        dirty,
        start,
    }
}

fn prepare_incremental_sequences<E>(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
    start: usize,
    map_prog: fn(PartFeatureProgramError) -> E,
) -> Result<IncSeqs, E> {
    let seq = body_dependencies::with_replacement_reads(candidate.effective_work_geometry())
        .map_err(map_prog)?;
    let prev = source.effective_work_geometry();
    let dirty = compute_dirty_features(source, candidate, &prev, &seq, start);
    Ok((prev, seq, dirty))
}

struct ChangedRangeOutput<'a, 'b> {
    working: Cow<'a, DocumentSnapshot>,
    eval: EvalState,
    ctrl: EvalCtrl<'b>,
    states: Vec<Arc<EvalState>>,
    evaluated_features: usize,
}

impl<'a, 'b> ChangedRangeOutput<'a, 'b> {
    fn new(
        working: Cow<'a, DocumentSnapshot>,
        eval: EvalState,
        ctrl: EvalCtrl<'b>,
        states: Vec<Arc<EvalState>>,
        evaluated_features: usize,
    ) -> Self {
        Self {
            working,
            eval,
            ctrl,
            states,
            evaluated_features,
        }
    }
}

fn finish_changed_range<E, C: FnMut() -> bool, R>(
    candidate: &DocumentSnapshot,
    mut out: ChangedRangeOutput<'_, '_>,
    backend: &PartKernelEvaluator<'_>,
    hooks: &mut IncrementalHooks<E, C, R>,
) -> Result<IncReplay, E> {
    out.eval.refresh_sketch_references(&out.working, backend);
    out.eval.health = out
        .ctrl
        .finish()
        .map_err(|e| (hooks.map_prog)(PartFeatureProgramError::Reads(e)))?;
    let opts = FinalizeOptions {
        solve_limits: hooks.options,
        cancelled: &mut hooks.cancelled,
        evaluated_features: out.evaluated_features,
    };
    finalize_incremental(candidate, out.working, out.eval, out.states, opts).map_err(hooks.map_prog)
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
    let (checkpoints, sketches) = if let Some(opts) = options {
        candidate.recompute_part_with_checkpoints_cancellable(backend, opts, cancelled)?
    } else {
        let cp = candidate.evaluate_part_with_checkpoints_cancellable(backend, cancelled)?;
        (cp, candidate.sketches.clone())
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
    let opts = FinalizeOptions::new(hooks.options, &mut hooks.cancelled, 0);
    finalize_incremental(candidate, Cow::Borrowed(candidate), eval, states, opts)
        .map_err(hooks.map_prog)
}

struct FinalizeOptions<'a, F> {
    solve_limits: Option<crate::eval_source::SketchSolveLimits>,
    cancelled: &'a mut F,
    evaluated_features: usize,
}

impl<'a, F> FinalizeOptions<'a, F> {
    fn new(
        solve_limits: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: &'a mut F,
        evaluated_features: usize,
    ) -> Self {
        Self {
            solve_limits,
            cancelled,
            evaluated_features,
        }
    }
}

fn finalize_incremental<Body: Clone, Failure: Clone, F: FnMut() -> bool>(
    candidate: &DocumentSnapshot,
    mut working: Cow<'_, DocumentSnapshot>,
    mut eval: PartFeatureEvaluation<Body, Failure>,
    mut states: Vec<Arc<PartFeatureEvaluation<Body, Failure>>>,
    opts: FinalizeOptions<'_, F>,
) -> Result<IncrementalPartReplay<Body, Failure>, PartFeatureProgramError> {
    if let Some(limits) = opts.solve_limits {
        solve_pending_incremental_sketches(&mut working, &eval, limits, opts.cancelled)?;
    }
    bind_incremental_sources(candidate, &working, &mut eval);
    if let Some(last) = states.last_mut() {
        *last = Arc::new(eval);
    }
    Ok(IncrementalPartReplay {
        checkpoints: PartReplayCheckpoints { states },
        sketches: working.into_owned().sketches,
        evaluated_features: opts.evaluated_features,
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
