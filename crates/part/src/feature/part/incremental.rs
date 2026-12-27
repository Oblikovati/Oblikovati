// SPDX-License-Identifier: GPL-2.0-only
//! Incremental checkpointed part replay skipping unchanged prefixes and independent features (#4210).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureProgramError, PartReplayCheckpoints,
    body_dependencies, checkpoints::copy_state, evaluate::require_replay_current,
    replay_boundary::feature_read_keys,
};
use crate::{
    document_sketch::DocumentSketches,
    feature::{
        FeatureEvaluationStatus, FeatureId, FeatureReadKey, FeatureReplayController,
        FeatureReplayStep, FeatureSequence,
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

impl PartReplayCheckpoints<NamedSolid, EvaluationFailure> {
    /// Incrementally replay `candidate` reusing unchanged prefix checkpoints and independent features.
    /// Example: `previous.replay_incremental(&snapshot, &mut backend, options, || cancelled)?`.
    pub fn replay_incremental(
        &self,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: impl FnMut() -> bool,
    ) -> Result<IncrementalPartReplay<NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
        self.replay_incremental_inner(
            candidate,
            backend,
            options,
            cancelled,
            |body| Ok(body.clone()),
            |err: PartFeatureProgramError| err,
        )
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
    ) -> Result<IncrementalPartReplay<NamedSolid, EvaluationFailure>, String> {
        self.replay_incremental_inner(candidate, backend, options, cancelled, rebind, |err| {
            err.to_string()
        })
    }

    #[allow(clippy::arc_with_non_send_sync)]
    fn replay_incremental_inner<E>(
        &self,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        options: Option<crate::eval_source::SketchSolveLimits>,
        mut cancelled: impl FnMut() -> bool,
        mut rebind: impl FnMut(&NamedSolid) -> Result<NamedSolid, E>,
        map_prog: fn(PartFeatureProgramError) -> E,
    ) -> Result<IncrementalPartReplay<NamedSolid, EvaluationFailure>, E> {
        let Some(source) = self.result().source.as_deref() else {
            return full_checkpointed(candidate, backend, options, cancelled).map_err(map_prog);
        };
        let Some(range) = source.part_replay_change(candidate) else {
            return carry_forward_unchanged(
                self,
                candidate,
                backend,
                options,
                &mut cancelled,
                &mut rebind,
                map_prog,
            );
        };
        if range.start == range.end && range.end == self.result().health().len() {
            return carry_forward_unchanged(
                self,
                candidate,
                backend,
                options,
                &mut cancelled,
                &mut rebind,
                map_prog,
            );
        }
        if range.start >= self.states.len() {
            return full_checkpointed(candidate, backend, options, cancelled).map_err(map_prog);
        }
        self.replay_changed_range(
            source,
            candidate,
            range,
            backend,
            options,
            &mut cancelled,
            &mut rebind,
            map_prog,
        )
    }

    #[allow(
        clippy::arc_with_non_send_sync,
        clippy::too_many_arguments,
        reason = "each input has a different owner and lifetime, thus a struct is the same list"
    )]
    fn replay_changed_range<E>(
        &self,
        source: &DocumentSnapshot,
        candidate: &DocumentSnapshot,
        range: crate::feature::FeatureReplayRange,
        backend: &mut PartKernelEvaluator<'_>,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: &mut impl FnMut() -> bool,
        rebind: &mut impl FnMut(&NamedSolid) -> Result<NamedSolid, E>,
        map_prog: fn(PartFeatureProgramError) -> E,
    ) -> Result<IncrementalPartReplay<NamedSolid, EvaluationFailure>, E> {
        let sequence =
            body_dependencies::with_replacement_reads(candidate.effective_work_geometry())
                .map_err(map_prog)?;
        let prev_sequence = source.effective_work_geometry();
        let dirty =
            compute_dirty_features(source, candidate, &prev_sequence, &sequence, range.start);
        let mut states = self.states[..=range.start].to_vec();
        let mut evaluation = self.states[range.start].try_map_bodies(|_, body| rebind(body))?;
        let mut controller = FeatureReplayController::new_with_parameters(
            &sequence,
            range,
            evaluation.health.clone(),
            &candidate.parameters,
        )
        .map_err(|e| map_prog(PartFeatureProgramError::Reads(e)))?;
        let mut working = Cow::Borrowed(candidate);
        let snap_arc = Arc::new(candidate.clone());
        let mut evaluated_features = 0usize;
        let mut idx = range.start;
        loop {
            require_replay_current(cancelled(), controller.records().len()).map_err(map_prog)?;
            let Some(step) = controller
                .advance()
                .map_err(|e| map_prog(PartFeatureProgramError::Reads(e)))?
            else {
                break;
            };
            if let FeatureReplayStep::Evaluate(id) = step {
                let can_carry =
                    can_carry_forward(self, &prev_sequence, &sequence, dirty.as_ref(), idx, id);
                evaluated_features += self.process_evaluate_step(
                    id,
                    idx,
                    can_carry,
                    &mut evaluation,
                    &mut controller,
                    &mut working,
                    backend,
                    options,
                    cancelled,
                    rebind,
                    map_prog,
                )?;
            }
            states.push(Arc::new(copy_state(
                &evaluation,
                controller.records(),
                &snap_arc,
            )));
            idx += 1;
        }
        evaluation.refresh_sketch_references(&working, backend);
        evaluation.health = controller
            .finish()
            .map_err(|e| map_prog(PartFeatureProgramError::Reads(e)))?;
        finalize_incremental(
            candidate,
            working,
            evaluation,
            states,
            options,
            cancelled,
            evaluated_features,
        )
        .map_err(map_prog)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "one step changes six states of the loop above, which the loop also uses alone"
    )]
    fn process_evaluate_step<E>(
        &self,
        id: FeatureId,
        idx: usize,
        can_carry: bool,
        evaluation: &mut PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
        controller: &mut FeatureReplayController<
            '_,
            PartFeatureDefinition,
            super::PartFeatureFailure<EvaluationFailure>,
        >,
        working: &mut Cow<'_, DocumentSnapshot>,
        backend: &mut PartKernelEvaluator<'_>,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: &mut impl FnMut() -> bool,
        rebind: &mut impl FnMut(&NamedSolid) -> Result<NamedSolid, E>,
        map_prog: fn(PartFeatureProgramError) -> E,
    ) -> Result<usize, E> {
        if can_carry {
            apply_feature_delta(
                evaluation,
                &self.states[idx],
                &self.states[idx + 1],
                id,
                rebind,
            )?;
            controller
                .record_result(id, Ok(()))
                .map_err(|e| map_prog(PartFeatureProgramError::Reads(e)))?;
            return Ok(0);
        }
        evaluation.refresh_sketch_references(working, backend);
        if let Some(opts) = options {
            evaluation
                .solve_feature_sketch(
                    working,
                    id,
                    opts,
                    controller.records().len(),
                    &mut *cancelled,
                )
                .map_err(map_prog)?;
        }
        let outcome = evaluation.evaluate_entry_timed(working, backend, id);
        controller
            .record_result(id, outcome)
            .map_err(|e| map_prog(PartFeatureProgramError::Reads(e)))?;
        Ok(1)
    }
}

fn full_checkpointed(
    candidate: &DocumentSnapshot,
    backend: &mut PartKernelEvaluator<'_>,
    options: Option<crate::eval_source::SketchSolveLimits>,
    cancelled: impl FnMut() -> bool,
) -> Result<IncrementalPartReplay<NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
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

fn carry_forward_unchanged<E>(
    previous: &PartReplayCheckpoints<NamedSolid, EvaluationFailure>,
    candidate: &DocumentSnapshot,
    backend: &PartKernelEvaluator<'_>,
    options: Option<crate::eval_source::SketchSolveLimits>,
    cancelled: &mut impl FnMut() -> bool,
    rebind: &mut impl FnMut(&NamedSolid) -> Result<NamedSolid, E>,
    map_prog: fn(PartFeatureProgramError) -> E,
) -> Result<IncrementalPartReplay<NamedSolid, EvaluationFailure>, E> {
    let states = previous.states.clone();
    let mut evaluation = previous.result().try_map_bodies(|_, body| rebind(body))?;
    evaluation.refresh_sketch_references(candidate, backend);
    finalize_incremental(
        candidate,
        Cow::Borrowed(candidate),
        evaluation,
        states,
        options,
        cancelled,
        0,
    )
    .map_err(map_prog)
}

fn finalize_incremental<Body: Clone, Failure: Clone>(
    candidate: &DocumentSnapshot,
    mut working: Cow<'_, DocumentSnapshot>,
    mut evaluation: PartFeatureEvaluation<Body, Failure>,
    mut states: Vec<Arc<PartFeatureEvaluation<Body, Failure>>>,
    options: Option<crate::eval_source::SketchSolveLimits>,
    cancelled: &mut impl FnMut() -> bool,
    evaluated_features: usize,
) -> Result<IncrementalPartReplay<Body, Failure>, PartFeatureProgramError> {
    if let Some(opts) = options {
        let owned = working.to_mut();
        let solved = owned.solve_pending_document_sketches_with_datums(
            opts,
            &mut *cancelled,
            &evaluation.datums,
        );
        require_replay_current(
            solved.report.cancelled || cancelled(),
            evaluation.health.len(),
        )?;
        owned.sketches = solved.candidate;
    }
    let output = Arc::new(working.as_ref().clone());
    let input = if candidate.sketches.same_recipe(&working.sketches) {
        Arc::clone(&output)
    } else {
        Arc::new(candidate.clone())
    };
    evaluation
        .datums
        .bind_part_sources(input, Arc::clone(&output));
    evaluation.source = Some(Arc::clone(&output));
    if let Some(last) = states.last_mut() {
        *last = Arc::new(evaluation);
    }
    Ok(IncrementalPartReplay {
        checkpoints: PartReplayCheckpoints { states },
        sketches: working.into_owned().sketches,
        evaluated_features,
    })
}

fn compute_dirty_features(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
    prev_seq: &FeatureSequence<PartFeatureDefinition>,
    curr_seq: &FeatureSequence<PartFeatureDefinition>,
    start: usize,
) -> Option<BTreeSet<FeatureId>> {
    let changed_sketches = if source.sketches.same_evaluated_state(&candidate.sketches) {
        BTreeSet::new()
    } else {
        source
            .sketches
            .changed_evaluated_sketches(&candidate.sketches)?
    };
    let changed_params = if source
        .parameters
        .same_evaluated_state(&candidate.parameters)
    {
        BTreeSet::new()
    } else {
        source
            .parameters
            .changed_evaluated_parameters(&candidate.parameters)?
    };
    let mut dirty = BTreeSet::new();
    let end = curr_seq.effective_end();
    for idx in start..end {
        let curr = &curr_seq.features()[idx];
        let id = curr.id();
        let recipe_same = prev_seq.features().get(idx).is_some_and(|prev| {
            prev.id() == id
                && prev.same_replay_recipe(curr)
                && source.freeform_cages.get(&id.0) == candidate.freeform_cages.get(&id.0)
        });
        if !recipe_same {
            dirty.insert(id);
            continue;
        }
        let Some(keys) = feature_read_keys(candidate, curr) else {
            dirty.insert(id);
            continue;
        };
        let reads_dirty = keys.iter().any(|key| match key {
            FeatureReadKey::Sketch(s) => changed_sketches.contains(s),
            FeatureReadKey::Parameter(p) => changed_params.contains(p),
            FeatureReadKey::Feature(f) => dirty.contains(f),
        });
        if reads_dirty {
            dirty.insert(id);
        }
    }
    Some(dirty)
}

fn can_carry_forward<Body, Failure>(
    previous: &PartReplayCheckpoints<Body, Failure>,
    prev_seq: &FeatureSequence<PartFeatureDefinition>,
    curr_seq: &FeatureSequence<PartFeatureDefinition>,
    dirty: Option<&BTreeSet<FeatureId>>,
    idx: usize,
    id: FeatureId,
) -> bool {
    let Some(dirty) = dirty else {
        return false;
    };
    if dirty.contains(&id) || idx + 1 >= previous.states.len() {
        return false;
    }
    let Some(curr) = curr_seq.features().get(idx) else {
        return false;
    };
    if !prev_seq
        .features()
        .get(idx)
        .is_some_and(|prev| prev.id() == id && prev.same_replay_recipe(curr))
    {
        return false;
    }
    let prev_after = &previous.states[idx + 1];
    let has_body_delta = prev_after.bodies.keys().any(|slot| slot.feature == id)
        || prev_after.deleted.contains_key(&id);
    if !has_body_delta {
        return false;
    }
    prev_after.health.get(idx).is_some_and(|rec| {
        rec.feature == id && matches!(rec.status, FeatureEvaluationStatus::Healthy)
    })
}

fn apply_feature_delta<Body, Failure, E>(
    target: &mut PartFeatureEvaluation<Body, Failure>,
    prev_before: &PartFeatureEvaluation<Body, Failure>,
    prev_after: &PartFeatureEvaluation<Body, Failure>,
    id: FeatureId,
    rebind: &mut impl FnMut(&Body) -> Result<Body, E>,
) -> Result<(), E> {
    for slot in prev_before.bodies.keys() {
        if !prev_after.bodies.contains_key(slot) {
            target.bodies.remove(slot);
        }
    }
    for (slot, body) in &prev_after.bodies {
        if slot.feature == id {
            target.bodies.insert(*slot, rebind(body)?);
        }
    }
    target
        .body_lineage
        .carry_forward_delta(&prev_before.body_lineage, &prev_after.body_lineage);
    if let Some(deleted) = prev_after.deleted.get(&id) {
        target.deleted.insert(id, deleted.clone());
    }
    if let Some(trace) = prev_after.patterns.get(&id) {
        target.patterns.insert(id, trace.clone());
    }
    if let Some(names) = prev_after.file_names.get(&id) {
        target.file_names.insert(id, names.clone());
    }
    if let Some(perf) = prev_after.perf.get(&id) {
        target.perf.insert(id, *perf);
    }
    Ok(())
}
