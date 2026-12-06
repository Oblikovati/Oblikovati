// SPDX-License-Identifier: GPL-2.0-only
//! Lazy-rebind replay helpers for preserved checkpoint prefixes (#4260).
use super::checkpoints::{PartCheckpointCandidate, PartCheckpointPrefix};
use oblikovati_model::{
    feature::part::{PartFeatureEvaluation, PartFeatureEvaluator},
    history::{DocumentEditHistory, DocumentSnapshot},
};

impl<Body, Failure: Clone> PartCheckpointPrefix<Body, Failure> {
    /// Replay an edited tail after rebinding only the starting boundary's bodies.
    pub fn prepare_checkpoints_rebound<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &self,
        history: &DocumentEditHistory,
        candidate: &DocumentSnapshot,
        backend: &mut B,
        rebind: impl FnMut(&Body) -> Result<Body, String>,
    ) -> Result<Option<PartCheckpointCandidate<Body, Failure>>, String>
    where
        Body: Clone,
    {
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
    pub fn prepare_candidate_rebound<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &self,
        history: &DocumentEditHistory,
        candidate: &DocumentSnapshot,
        backend: &mut B,
        rebind: impl FnMut(&Body) -> Result<Body, String>,
    ) -> Result<Option<PartFeatureEvaluation<Body, Failure>>, String>
    where
        Body: Clone,
    {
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
        let replay = self
            .published
            .checkpoints
            .replay_candidate_tail_rebound(&part_candidate, backend, rebind)?;
        if !self.published.is_active() || !self.published.scope.is_current(history) {
            return Err("part checkpoints: expected an unchanged owner after replay".into());
        }
        Ok(Some(replay))
    }
}
