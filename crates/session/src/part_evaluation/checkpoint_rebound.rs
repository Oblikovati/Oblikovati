// SPDX-License-Identifier: GPL-2.0-only
//! Lazy-rebind replay helpers for preserved checkpoint prefixes (#4260).
use super::checkpoints::{PartCheckpointCandidate, PartCheckpointPrefix};
use oblikovati_martensite::{EvaluationFailure, NamedSolid, PartKernelEvaluator};
use oblikovati_model::{
    feature::part::PartFeatureEvaluation,
    history::{DocumentEditHistory, DocumentSnapshot},
};

impl PartCheckpointPrefix<NamedSolid, EvaluationFailure> {
    /// Replay an edited tail after rebinding only the starting boundary's bodies.
    pub fn prepare_checkpoints_rebound(
        &self,
        history: &DocumentEditHistory,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        rebind: impl FnMut(&NamedSolid) -> Result<NamedSolid, String>,
    ) -> Result<Option<PartCheckpointCandidate<NamedSolid, EvaluationFailure>>, String> {
        self.validate_history(history)?;
        let part_candidate = candidate.part_eval_snapshot();
        if self
            .published
            .checkpoints
            .result()
            .replay_change(&part_candidate)
            .is_none()
        {
            return Ok(None);
        }
        let checkpoints = self.published.checkpoints.replay_with_checkpoints_rebound(
            &part_candidate,
            backend,
            rebind,
            || !self.published.is_active() || self.published.scope.is_superseded(),
        )?;
        if !self.published.is_active() || !self.published.scope.is_current(history) {
            return Err("part checkpoints: expected an unchanged owner after replay".into());
        }
        Ok(Some(PartCheckpointCandidate::new(
            self.published.document,
            self.published.scope.clone(),
            candidate.clone(),
            checkpoints,
            self.published.lease(),
        )))
    }

    /// Replay the earliest dirty tail after rebinding only the starting boundary's bodies.
    pub fn prepare_candidate_rebound(
        &self,
        history: &DocumentEditHistory,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        rebind: impl FnMut(&NamedSolid) -> Result<NamedSolid, String>,
    ) -> Result<Option<PartFeatureEvaluation<NamedSolid, EvaluationFailure>>, String> {
        if !self.published.is_active() || !self.published.scope.is_current(history) {
            return Err("part checkpoints: expected the current owning history".into());
        }
        let part_candidate = candidate.part_eval_snapshot();
        if self
            .published
            .checkpoints
            .result()
            .replay_change(&part_candidate)
            .is_none()
        {
            return Ok(None);
        }
        let replay = self.published.checkpoints.replay_candidate_tail_rebound(
            &part_candidate,
            backend,
            rebind,
        )?;
        if !self.published.is_active() || !self.published.scope.is_current(history) {
            return Err("part checkpoints: expected an unchanged owner after replay".into());
        }
        Ok(Some(replay))
    }
}
