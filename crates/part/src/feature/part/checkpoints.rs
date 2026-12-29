// SPDX-License-Identifier: GPL-2.0-only
//! Retain ordered replay state before each feature without reevaluating its prefix.
use super::{
    BorrowedPartReplay, PartFeatureEvaluation, PartFeatureFailure, PartFeatureProgramError,
};
use crate::feature::FeatureHealthRecord;
use crate::history::DocumentSnapshot;
use crate::kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator};
use std::sync::Arc;

/// A checkpoint set and the solved sketches that produced it.
pub type CheckpointedPart<Body, Failure> = (
    PartReplayCheckpoints<Body, Failure>,
    crate::document_sketch::DocumentSketches,
);

/// Complete prefix states from one replay; the owner must guard document and policy freshness.
pub struct PartReplayCheckpoints<Body, Failure> {
    pub(super) states: Vec<Arc<PartFeatureEvaluation<Body, Failure>>>,
}
impl<Body, Failure> PartReplayCheckpoints<Body, Failure> {
    /// Borrow the final state; example: `checkpoints.result()` after a complete replay.
    pub fn result(&self) -> &PartFeatureEvaluation<Body, Failure> {
        self.states
            .last()
            .expect("a replay always has its empty prefix")
    }
    /// Count feature boundaries, including the empty prefix; example: `checkpoints.len()`.
    pub fn len(&self) -> usize {
        self.states.len()
    }
    /// Report whether there are no boundaries; example: `checkpoints.is_empty()`.
    pub fn is_empty(&self) -> bool {
        self.states.is_empty()
    }
    /// Extend retained boundaries with one appended feature state when the prefix matches (#4217).
    pub fn with_appended_state(&self, next: PartFeatureEvaluation<Body, Failure>) -> Option<Self>
    where
        Body: Clone,
        Failure: Clone,
    {
        if next.health().len() != self.states.len() {
            return None;
        }
        next.source.as_ref()?;
        let mut states = Vec::with_capacity(self.states.len() + 1);
        states.extend(self.states.iter().cloned());
        states.push(Arc::new(next));
        Some(Self { states })
    }
}
impl<Body, Failure: Clone> PartReplayCheckpoints<Body, Failure> {
    /// Capture every boundary without changing its source or lineage.
    /// Example: `checkpoints.try_map_bodies(|feature, body| capture(feature, body))?`.
    pub fn try_map_bodies<Mapped, E>(
        &self,
        mut capture: impl FnMut(crate::feature::FeatureId, &Body) -> Result<Mapped, E>,
    ) -> Result<PartReplayCheckpoints<Mapped, Failure>, E> {
        let states = self
            .states
            .iter()
            .map(|state| state.try_map_bodies(&mut capture).map(Arc::new))
            .collect::<Result<_, _>>()?;
        Ok(PartReplayCheckpoints { states })
    }
}
type TailCheckpoint<'a> = (
    &'a PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    crate::feature::FeatureReplayRange,
);

impl PartReplayCheckpoints<NamedSolid, EvaluationFailure> {
    fn resolve_tail_checkpoint<'a>(
        &'a self,
        candidate: &DocumentSnapshot,
    ) -> Result<TailCheckpoint<'a>, String> {
        let start = self.tail_change_start(candidate)?;
        let checkpoint = self
            .states
            .get(start)
            .ok_or_else(|| missing_checkpoint_err(start))?;
        let end = candidate
            .part_replay_range()
            .map_err(|e| e.to_string())?
            .end;
        validate_tail_range(start, end)?;
        Ok((
            checkpoint,
            crate::feature::FeatureReplayRange { start, end },
        ))
    }

    fn tail_change_start(&self, candidate: &DocumentSnapshot) -> Result<usize, String> {
        self.result()
            .replay_change(candidate)
            .map(|change| change.start)
            .ok_or_else(|| "part checkpoint: expected changed evaluated inputs".into())
    }

    /// Replay from the earliest changed boundary, retaining earlier bodies by reference.
    /// Example: `checkpoints.replay_candidate_tail(&edited, &mut backend)?`.
    pub fn replay_candidate_tail<'a>(
        &'a self,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
    ) -> Result<BorrowedPartReplay<'a, NamedSolid, EvaluationFailure>, String> {
        let (checkpoint, range) = self.resolve_tail_checkpoint(candidate)?;
        checkpoint.replay_tail(candidate, backend, range)
    }

    /// Replay from the earliest changed boundary after rebinding only that boundary's bodies.
    pub fn replay_candidate_tail_rebound(
        &self,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        mut rebind: impl FnMut(&NamedSolid) -> Result<NamedSolid, String>,
    ) -> Result<PartFeatureEvaluation<NamedSolid, EvaluationFailure>, String> {
        let (checkpoint, range) = self.resolve_tail_checkpoint(candidate)?;
        let rebound = checkpoint.try_map_bodies(|_, body| rebind(body))?;
        let borrowed = rebound.replay_tail(candidate, backend, range)?;
        borrowed.try_map_bodies(|_, body| Ok::<_, String>(body.clone()))
    }
}
impl DocumentSnapshot {
    /// Evaluate once and retain each ordered prefix; example: `snapshot.evaluate_part_with_checkpoints(&mut backend)?`.
    /// Native bodies must clone as immutable handles, and the caller owns generation and policy checks.
    pub fn evaluate_part_with_checkpoints(
        &self,
        backend: &mut PartKernelEvaluator<'_>,
    ) -> Result<PartReplayCheckpoints<NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
        self.evaluate_part_with_checkpoints_cancellable(backend, || false)
    }
    /// Discard all checkpoints when the owning generation is cancelled.
    /// Example: `snapshot.evaluate_part_with_checkpoints_cancellable(&mut backend, || superseded())?`.
    pub fn evaluate_part_with_checkpoints_cancellable(
        &self,
        backend: &mut PartKernelEvaluator<'_>,
        cancelled: impl FnMut() -> bool,
    ) -> Result<PartReplayCheckpoints<NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
        self.checkpoints_with_options(backend, None, cancelled)
            .map(|(checkpoints, _)| checkpoints)
    }
    /// Solve sketches in feature order and retain checkpoints for the solved inputs.
    /// Example: `snapshot.recompute_part_with_checkpoints_cancellable(&mut backend, options, || superseded())?`.
    pub fn recompute_part_with_checkpoints_cancellable(
        &self,
        backend: &mut PartKernelEvaluator<'_>,
        options: crate::eval_source::SketchSolveLimits,
        cancelled: impl FnMut() -> bool,
    ) -> Result<CheckpointedPart<NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
        self.checkpoints_with_options(backend, Some(options), cancelled)
    }
    #[allow(clippy::arc_with_non_send_sync)]
    fn checkpoints_with_options(
        &self,
        backend: &mut PartKernelEvaluator<'_>,
        options: Option<crate::eval_source::SketchSolveLimits>,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<CheckpointedPart<NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
        let source = Arc::new(self.clone());
        let mut states = vec![Arc::new(copy_state(
            &PartFeatureEvaluation::empty(),
            &[],
            &source,
        ))];
        let (evaluation, candidate) = self.replay_part_with_sketches_observed(
            backend,
            options,
            &mut cancelled,
            &mut |state, health| states.push(Arc::new(copy_state(state, health, &source))),
        )?;
        finish_checkpoints(states, evaluation, candidate, cancelled())
    }
}

fn missing_checkpoint_err(start: usize) -> String {
    format!("part checkpoint {start}: expected a retained prefix boundary")
}

fn validate_tail_range(start: usize, end: usize) -> Result<(), String> {
    if start > end {
        return Err(format!(
            "part checkpoint {start}, end {end}: expected a valid replay range"
        ));
    }
    Ok(())
}

#[allow(clippy::arc_with_non_send_sync)]
fn finish_checkpoints(
    mut states: Vec<Arc<PartFeatureEvaluation<NamedSolid, EvaluationFailure>>>,
    evaluation: PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    candidate: std::borrow::Cow<'_, DocumentSnapshot>,
    was_cancelled: bool,
) -> Result<CheckpointedPart<NamedSolid, EvaluationFailure>, PartFeatureProgramError> {
    if was_cancelled {
        return Err(PartFeatureProgramError::Cancelled {
            completed: evaluation.health().len(),
        });
    }
    *states.last_mut().expect("empty prefix exists") = Arc::new(evaluation);
    Ok((
        PartReplayCheckpoints { states },
        candidate.into_owned().sketches,
    ))
}
pub(super) fn copy_state<Body: Clone, Failure: Clone>(
    state: &PartFeatureEvaluation<Body, Failure>,
    health: &[FeatureHealthRecord<PartFeatureFailure<Failure>>],
    source: &Arc<DocumentSnapshot>,
) -> PartFeatureEvaluation<Body, Failure> {
    PartFeatureEvaluation {
        datums: state.datums.clone(),
        bodies: state.bodies.clone(),
        body_lineage: state.body_lineage.clone(),
        deleted: state.deleted.clone(),
        patterns: state.patterns.clone(),
        file_names: state.file_names.clone(),
        live_inputs: state.live_inputs.clone(),
        health: health.to_vec(),
        perf: state.perf.clone(),
        source: Some(Arc::clone(source)),
    }
}
