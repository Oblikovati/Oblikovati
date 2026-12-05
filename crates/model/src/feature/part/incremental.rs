// SPDX-License-Identifier: GPL-2.0-only
//! Incremental checkpointed part replay skipping unchanged prefixes and independent features (#4210).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureProgramError,
    PartReplayCheckpoints, body_dependencies, checkpoints::copy_state,
    evaluate::require_replay_current, replay_boundary::feature_read_keys,
};
use crate::{
    document_sketch::DocumentSketches,
    feature::{
        FeatureEvaluationStatus, FeatureId, FeatureReadKey, FeatureReplayController,
        FeatureReplayStep, FeatureSequence,
    },
    history::DocumentSnapshot,
};
use std::{borrow::Cow, collections::BTreeSet, sync::Arc};

/// Result of an incremental replay against retained checkpoints.
pub struct IncrementalPartReplay<Body, Failure> {
    pub checkpoints: PartReplayCheckpoints<Body, Failure>,
    pub sketches: DocumentSketches,
    pub evaluated_features: usize,
}

impl<Body: Clone, Failure: Clone> PartReplayCheckpoints<Body, Failure> {
    /// Incrementally replay `candidate` reusing unchanged prefix checkpoints and independent features.
    /// Example: `previous.replay_incremental(&snapshot, &mut backend, options, || cancelled)?`.
    pub fn replay_incremental<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &self,
        candidate: &DocumentSnapshot,
        backend: &mut B,
        options: Option<oblikovati_solve::nonlinear::SolveOptions>,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<IncrementalPartReplay<Body, Failure>, PartFeatureProgramError> {
        let Some(source) = self.result().source.as_deref() else {
            return full_checkpointed(candidate, backend, options, cancelled);
        };
        let Some(range) = source.part_replay_change(candidate) else {
            return carry_forward_unchanged(self, candidate, backend, options, &mut cancelled);
        };
        if range.start == range.end && range.end == self.result().health().len() {
            return carry_forward_unchanged(self, candidate, backend, options, &mut cancelled);
        }
        if range.start >= self.states.len() {
            return full_checkpointed(candidate, backend, options, cancelled);
        }
        let sequence =
            body_dependencies::with_replacement_reads(candidate.effective_work_geometry())?;
        let prev_sequence = source.effective_work_geometry();
        let dirty =
            compute_dirty_features(source, candidate, &prev_sequence, &sequence, range.start);
        let mut states = self.states[..=range.start].to_vec();
        let mut evaluation = (*self.states[range.start]).clone();
        let mut controller = FeatureReplayController::new_with_parameters(
            &sequence,
            range,
            evaluation.health.clone(),
            &candidate.parameters,
        )
        .map_err(PartFeatureProgramError::Reads)?;
        let mut working = Cow::Borrowed(candidate);
        let snap_arc = Arc::new(candidate.clone());
        let mut evaluated_features = 0usize;
        let mut idx = range.start;
        loop {
            require_replay_current(cancelled(), controller.records().len())?;
            let Some(step) = controller
                .advance()
                .map_err(PartFeatureProgramError::Reads)?
            else {
                break;
            };
            if let FeatureReplayStep::Evaluate(id) = step {
                if can_carry_forward(self, &prev_sequence, &sequence, dirty.as_ref(), idx, id) {
                    apply_feature_delta(
                        &mut evaluation,
                        &self.states[idx],
                        &self.states[idx + 1],
                        id,
                    );
                    controller
                        .record_result(id, Ok(()))
                        .map_err(PartFeatureProgramError::Reads)?;
                } else {
                    evaluation.refresh_sketch_references(&working, backend);
                    if let Some(opts) = options {
                        evaluation.solve_feature_sketch(
                            &mut working,
                            id,
                            opts,
                            controller.records().len(),
                            &mut cancelled,
                        )?;
                    }
                    let outcome = evaluation.evaluate_entry_timed(&working, backend, id);
                    evaluated_features += 1;
                    controller
                        .record_result(id, outcome)
                        .map_err(PartFeatureProgramError::Reads)?;
                }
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
            .map_err(PartFeatureProgramError::Reads)?;
        finalize_incremental(
            candidate,
            working,
            evaluation,
            states,
            options,
            &mut cancelled,
            evaluated_features,
        )
    }
}

fn full_checkpointed<B: PartFeatureEvaluator>(
    candidate: &DocumentSnapshot,
    backend: &mut B,
    options: Option<oblikovati_solve::nonlinear::SolveOptions>,
    cancelled: impl FnMut() -> bool,
) -> Result<IncrementalPartReplay<B::Body, B::Failure>, PartFeatureProgramError>
where
    B::Body: Clone,
    B::Failure: Clone,
{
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

fn carry_forward_unchanged<B: PartFeatureEvaluator>(
    previous: &PartReplayCheckpoints<B::Body, B::Failure>,
    candidate: &DocumentSnapshot,
    backend: &B,
    options: Option<oblikovati_solve::nonlinear::SolveOptions>,
    cancelled: &mut impl FnMut() -> bool,
) -> Result<IncrementalPartReplay<B::Body, B::Failure>, PartFeatureProgramError>
where
    B::Body: Clone,
    B::Failure: Clone,
{
    let states = previous.states.clone();
    let mut evaluation = previous.result().clone();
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
}

fn finalize_incremental<Body: Clone, Failure: Clone>(
    candidate: &DocumentSnapshot,
    mut working: Cow<'_, DocumentSnapshot>,
    mut evaluation: PartFeatureEvaluation<Body, Failure>,
    mut states: Vec<Arc<PartFeatureEvaluation<Body, Failure>>>,
    options: Option<oblikovati_solve::nonlinear::SolveOptions>,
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
        let recipe_same = prev_seq
            .features()
            .get(idx)
            .is_some_and(|prev| prev.id() == id && prev.same_replay_recipe(curr));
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

fn apply_feature_delta<Body: Clone, Failure>(
    target: &mut PartFeatureEvaluation<Body, Failure>,
    prev_before: &PartFeatureEvaluation<Body, Failure>,
    prev_after: &PartFeatureEvaluation<Body, Failure>,
    id: FeatureId,
) {
    for slot in prev_before.bodies.keys() {
        if !prev_after.bodies.contains_key(slot) {
            target.bodies.remove(slot);
        }
    }
    for (slot, body) in &prev_after.bodies {
        if slot.feature == id {
            target.bodies.insert(*slot, body.clone());
        }
    }
    target
        .body_lineage
        .carry_forward_delta(&prev_before.body_lineage, &prev_after.body_lineage);
    if let Some(deleted) = prev_after.deleted.get(&id) {
        target.deleted.insert(id, deleted.clone());
    }
    if let Some(perf) = prev_after.perf.get(&id) {
        target.perf.insert(id, *perf);
    }
}
