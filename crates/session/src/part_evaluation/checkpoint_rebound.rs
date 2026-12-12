// SPDX-License-Identifier: GPL-2.0-only
//! Lazy-rebind replay helpers for preserved checkpoint prefixes (#4260).
use super::{
    PartCandidateResult,
    checkpoints::{PartCheckpointCandidate, PartCheckpointPrefix},
};
use oblikovati_martensite::{EvaluationFailure, NamedSolid, PartKernelEvaluator};
use oblikovati_model::{
    feature::part::PartFeatureEvaluation,
    history::{DocumentEditHistory, DocumentSnapshot},
};

impl PartCheckpointPrefix<NamedSolid, EvaluationFailure> {
    fn prepare_replay_snapshot(
        &self,
        history: &DocumentEditHistory,
        candidate: &DocumentSnapshot,
    ) -> Result<Option<oblikovati_model::history::PartEvalSnapshot>, String> {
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
        Ok(Some(part_candidate))
    }

    fn ensure_unchanged_after_replay(&self, history: &DocumentEditHistory) -> Result<(), String> {
        if !self.published.is_active() || !self.published.scope.is_current(history) {
            return Err("part checkpoints: expected an unchanged owner after replay".into());
        }
        Ok(())
    }

    /// Replay an edited tail and retain all resulting boundaries before commit.
    ///
    /// # Example
    /// ```no_run
    /// fn prep(p: &oblikovati_session::part_evaluation::PartCheckpointPrefix<oblikovati_martensite::NamedSolid, oblikovati_martensite::EvaluationFailure>, h: &oblikovati_model::history::DocumentEditHistory, c: &oblikovati_model::history::DocumentSnapshot, b: &mut oblikovati_martensite::PartKernelEvaluator<'_>) { let _ = p.prepare_checkpoints(h, c, b); }
    /// ```
    pub fn prepare_checkpoints(
        &self,
        history: &DocumentEditHistory,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
    ) -> Result<Option<PartCheckpointCandidate<NamedSolid, EvaluationFailure>>, String> {
        let Some(part_candidate) = self.prepare_replay_snapshot(history, candidate)? else {
            return Ok(None);
        };
        let checkpoints =
            self.published
                .checkpoints
                .replay_with_checkpoints(&part_candidate, backend, || {
                    !self.published.is_active() || self.published.scope.is_superseded()
                })?;
        self.finish_checkpoint_candidate(history, candidate, checkpoints)
    }

    /// Replay the earliest dirty tail while the source history is still current.
    ///
    /// # Example
    /// ```no_run
    /// fn prep(p: &oblikovati_session::part_evaluation::PartCheckpointPrefix<oblikovati_martensite::NamedSolid, oblikovati_martensite::EvaluationFailure>, h: &oblikovati_model::history::DocumentEditHistory, c: &oblikovati_model::history::DocumentSnapshot, b: &mut oblikovati_martensite::PartKernelEvaluator<'_>) { let _ = p.prepare_candidate(h, c, b); }
    /// ```
    pub fn prepare_candidate<'a>(
        &'a self,
        history: &DocumentEditHistory,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
    ) -> Result<Option<PartCandidateResult<'a, NamedSolid, EvaluationFailure>>, String> {
        let Some(part_candidate) = self.prepare_replay_snapshot(history, candidate)? else {
            return Ok(None);
        };
        let replay = self
            .published
            .checkpoints
            .replay_candidate_tail(&part_candidate, backend)?;
        self.ensure_unchanged_after_replay(history)?;
        Ok(Some(PartCandidateResult {
            document: self.published.document,
            source: self.published.scope.clone(),
            candidate: candidate.clone(),
            replay,
            lease: self.published.lease(),
        }))
    }

    /// Replay an edited tail after rebinding only the starting boundary's bodies.
    ///
    /// # Example
    /// ```no_run
    /// fn prep(p: &oblikovati_session::part_evaluation::PartCheckpointPrefix<oblikovati_martensite::NamedSolid, oblikovati_martensite::EvaluationFailure>, h: &oblikovati_model::history::DocumentEditHistory, c: &oblikovati_model::history::DocumentSnapshot, b: &mut oblikovati_martensite::PartKernelEvaluator<'_>) { let _ = p.prepare_checkpoints_rebound(h, c, b, |s| Ok(s.clone())); }
    /// ```
    pub fn prepare_checkpoints_rebound(
        &self,
        history: &DocumentEditHistory,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        rebind: impl FnMut(&NamedSolid) -> Result<NamedSolid, String>,
    ) -> Result<Option<PartCheckpointCandidate<NamedSolid, EvaluationFailure>>, String> {
        let Some(part_candidate) = self.prepare_replay_snapshot(history, candidate)? else {
            return Ok(None);
        };
        let checkpoints = self.published.checkpoints.replay_with_checkpoints_rebound(
            &part_candidate,
            backend,
            rebind,
            || !self.published.is_active() || self.published.scope.is_superseded(),
        )?;
        self.finish_checkpoint_candidate(history, candidate, checkpoints)
    }

    fn finish_checkpoint_candidate(
        &self,
        history: &DocumentEditHistory,
        candidate: &DocumentSnapshot,
        checkpoints: oblikovati_model::feature::part::PartReplayCheckpoints<
            NamedSolid,
            EvaluationFailure,
        >,
    ) -> Result<Option<PartCheckpointCandidate<NamedSolid, EvaluationFailure>>, String> {
        self.ensure_unchanged_after_replay(history)?;
        Ok(Some(PartCheckpointCandidate::new(
            self.published.document,
            self.published.scope.clone(),
            candidate.clone(),
            checkpoints,
            self.published.lease(),
        )))
    }

    /// Replay the earliest dirty tail after rebinding only the starting boundary's bodies.
    ///
    /// # Example
    /// ```no_run
    /// fn prep(p: &oblikovati_session::part_evaluation::PartCheckpointPrefix<oblikovati_martensite::NamedSolid, oblikovati_martensite::EvaluationFailure>, h: &oblikovati_model::history::DocumentEditHistory, c: &oblikovati_model::history::DocumentSnapshot, b: &mut oblikovati_martensite::PartKernelEvaluator<'_>) { let _ = p.prepare_candidate_rebound(h, c, b, |s| Ok(s.clone())); }
    /// ```
    pub fn prepare_candidate_rebound(
        &self,
        history: &DocumentEditHistory,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        rebind: impl FnMut(&NamedSolid) -> Result<NamedSolid, String>,
    ) -> Result<Option<PartFeatureEvaluation<NamedSolid, EvaluationFailure>>, String> {
        let Some(part_candidate) = self.prepare_replay_snapshot(history, candidate)? else {
            return Ok(None);
        };
        let replay = self.published.checkpoints.replay_candidate_tail_rebound(
            &part_candidate,
            backend,
            rebind,
        )?;
        self.ensure_unchanged_after_replay(history)?;
        Ok(Some(replay))
    }
}
