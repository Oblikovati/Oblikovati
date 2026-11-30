// SPDX-License-Identifier: GPL-2.0-only
//! Generation-checked reads on private candidate part evaluations.
use super::*;
use oblikovati_model::history::DocumentEditHistory;

impl<Body, Failure: Clone> PartCandidateResult<'_, Body, Failure> {
    /// Copy a private preview while retaining the source generation guard.
    /// Example: `candidate.copy_current(history)?` before rendering.
    pub fn copy_current(
        &self,
        history: &DocumentEditHistory,
    ) -> Result<PartFeatureEvaluation<Body, Failure>, String>
    where
        Body: Clone,
    {
        if !super::retained::lease_is_active(&self.lease) || !self.source.is_current(history) {
            return Err("part candidate preview: expected its current owning history".into());
        }
        let evaluation = self
            .replay
            .try_map_bodies(|_, body| Ok::<_, String>(body.clone()))?;
        if !super::retained::lease_is_active(&self.lease) || !self.source.is_current(history) {
            return Err("part candidate preview: expected an unchanged owner after copying".into());
        }
        Ok(evaluation)
    }
}

impl<Body, Failure> PartCandidateResult<'_, Body, Failure> {
    /// Inspect a candidate body while its source prefix remains current.
    /// Example: `candidate.inspect_body(&history, feature, |body| body.mass())?`.
    /// ```compile_fail
    /// use oblikovati_model::{feature::FeatureId, history::DocumentEditHistory};
    /// use oblikovati_session::part_evaluation::PartCandidateResult;
    /// fn escape<'a>(candidate: &'a PartCandidateResult<'_, f64, ()>, history: &'a DocumentEditHistory) -> &'a f64 {
    ///     candidate.inspect_body(history, FeatureId(1), |body| body).unwrap().unwrap()
    /// }
    /// ```
    pub fn inspect_body<R>(
        &self,
        history: &DocumentEditHistory,
        feature: oblikovati_model::feature::FeatureId,
        inspect: impl FnOnce(&Body) -> R,
    ) -> Result<Option<R>, String> {
        self.require_current_source(history, feature)?;
        let result = self.replay.body(feature).map(inspect);
        self.require_current_source(history, feature)?;
        Ok(result)
    }
    fn require_current_source(
        &self,
        history: &DocumentEditHistory,
        feature: oblikovati_model::feature::FeatureId,
    ) -> Result<(), String> {
        if !super::retained::lease_is_active(&self.lease) || !self.source.is_current(history) {
            return Err(format!(
                "candidate feature {feature:?}: expected its current source prefix"
            ));
        }
        Ok(())
    }
}
