// SPDX-License-Identifier: GPL-2.0-only
//! Replay a candidate tail while borrowing an unchanged complete prefix.
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::{
    feature::{FeatureHealthRecord, FeatureId, FeatureReplayController, FeatureReplayRange},
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};
use std::borrow::Cow;

/// A private candidate result replayed after an unchanged complete prefix.
pub struct BorrowedPartReplay<'a, Body, Failure>(
    PartFeatureEvaluation<Body, Failure>,
    std::marker::PhantomData<&'a ()>,
);
impl<Body, Failure> BorrowedPartReplay<'_, Body, Failure> {
    /// Inspect ordered candidate health; example: `candidate.health()` after preview.
    pub fn health(&self) -> &[FeatureHealthRecord<PartFeatureFailure<Failure>>] {
        self.0.health()
    }
    /// Count live candidate bodies; example: `candidate.body_count()` for a command reply.
    pub fn body_count(&self) -> usize {
        self.0.ordered_bodies().count()
    }
    /// Check a current candidate output; example: `candidate.has_body(feature)`.
    pub fn has_body(&self, feature: FeatureId) -> bool {
        self.0.body(feature).is_some()
    }
    /// Borrow a candidate body for exact validation; example: `candidate.body(feature)`.
    pub fn body(&self, feature: FeatureId) -> Option<&Body> {
        self.0.body(feature)
    }
    /// Resolve a producer through later body replacements; example: `candidate.body_from_source(feature)?`.
    pub fn body_from_source(&self, feature: FeatureId) -> Result<&Body, String> {
        self.0.body_from_source(feature)
    }
}

impl<Body, Failure: Clone> BorrowedPartReplay<'_, Body, Failure> {
    /// Capture every live body through the backend without changing the candidate.
    /// Example: `candidate.try_map_bodies(|id, body| copy(id, body))?`.
    pub fn try_map_bodies<Mapped, E>(
        &self,
        mut capture: impl FnMut(FeatureId, &Body) -> Result<Mapped, E>,
    ) -> Result<PartFeatureEvaluation<Mapped, Failure>, E> {
        self.0.try_map_bodies(|id, body| capture(id, body))
    }
}

impl<Body, Failure: Clone> PartFeatureEvaluation<Body, Failure> {
    /// Capture each body while retaining the exact replay metadata.
    /// Example: `result.try_map_bodies(|feature, body| capture(feature, body))?`.
    pub fn try_map_bodies<Mapped, E>(
        &self,
        mut capture: impl FnMut(FeatureId, &Body) -> Result<Mapped, E>,
    ) -> Result<PartFeatureEvaluation<Mapped, Failure>, E> {
        let bodies = self
            .bodies
            .iter()
            .map(|(id, body)| capture(id.feature, body).map(|b| (*id, b)))
            .collect::<Result<_, _>>()?;
        Ok(self.with_mapped_bodies(bodies))
    }

    fn with_mapped_bodies<Mapped>(
        &self,
        bodies: std::collections::BTreeMap<super::body_lineage::BodySlot, Mapped>,
    ) -> PartFeatureEvaluation<Mapped, Failure> {
        PartFeatureEvaluation {
            datums: self.datums.clone(),
            bodies,
            body_lineage: self.body_lineage.clone(),
            deleted: self.deleted.clone(),
            patterns: self.patterns.clone(),
            file_names: self.file_names.clone(),
            live_inputs: self.live_inputs.clone(),
            health: self.health.clone(),
            perf: self.perf.clone(),
            source: self.source.clone(),
        }
    }
}

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    /// Borrow the evaluated recipe for independent presentation replay; example: `evaluation.replay_snapshot()`.
    pub fn replay_snapshot(&self) -> Option<&std::sync::Arc<DocumentSnapshot>> {
        self.source.as_ref()
    }
    /// Find a possible dirty tail since this result's source recipe.
    /// Example: `evaluation.replay_change(&candidate)` before planning a replay.
    pub fn replay_change(&self, candidate: &DocumentSnapshot) -> Option<FeatureReplayRange> {
        self.source
            .as_deref()
            .and_then(|source| source.part_replay_change(candidate))
    }
}

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    /// Replay a candidate after an unchanged complete prefix, without publishing it.
    /// Example: `current.replay_candidate_tail(&candidate, &mut backend)?`.
    /// The caller must keep the original result's document and policy current.
    pub fn replay_candidate_tail<'a>(
        &'a self,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
    ) -> Result<BorrowedPartReplay<'a, NamedSolid, EvaluationFailure>, String> {
        let range = self.validate_candidate_tail_range(candidate)?;
        self.replay_tail(candidate, backend, range)
    }

    fn validate_candidate_tail_range(
        &self,
        candidate: &DocumentSnapshot,
    ) -> Result<FeatureReplayRange, String> {
        let source = self
            .source
            .as_deref()
            .ok_or("part prefix: expected its source recipe")?;
        let expected = self.health.len();
        let end = candidate_replay_end(candidate)?;
        let changed = changed_tail_range(source, candidate)?;
        if changed.start != expected || expected > end {
            return Err(prefix_mismatch_err(expected, changed));
        }
        Ok(FeatureReplayRange {
            start: expected,
            end,
        })
    }

    pub(super) fn replay_tail<'a>(
        &'a self,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        range: FeatureReplayRange,
    ) -> Result<BorrowedPartReplay<'a, NamedSolid, EvaluationFailure>, String> {
        let seq =
            super::body_dependencies::with_replacement_reads(candidate.effective_work_geometry())
                .map_err(|e| e.to_string())?;
        let mut ctrl = FeatureReplayController::new_with_parameters(
            &seq,
            range,
            self.health.clone(),
            &candidate.parameters,
        )
        .map_err(|e| e.to_string())?;
        let mut result = self.run_tail_replay(candidate, backend, &mut ctrl)?;
        result.health = ctrl.finish().map_err(|e| e.to_string())?;
        Ok(BorrowedPartReplay(result, std::marker::PhantomData))
    }

    fn run_tail_replay(
        &self,
        candidate: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        ctrl: &mut FeatureReplayController<
            '_,
            super::PartFeatureDefinition,
            super::PartFeatureFailure<EvaluationFailure>,
        >,
    ) -> Result<Self, String> {
        let mut result = self.clone_prefix();
        let mut cow = Cow::Borrowed(candidate);
        result
            .replay(&mut cow, backend, ctrl, None, &mut || false)
            .map_err(|e| e.to_string())?;
        result.refresh_sketch_references(&cow, backend);
        result.source = Some(std::sync::Arc::new(cow.as_ref().clone()));
        Ok(result)
    }
    fn clone_prefix(&self) -> Self {
        Self {
            datums: self.datums.clone(),
            bodies: self.bodies.clone(),
            body_lineage: self.body_lineage.clone(),
            deleted: self.deleted.clone(),
            patterns: self.patterns.clone(),
            file_names: self.file_names.clone(),
            live_inputs: self.live_inputs.clone(),
            health: self.health.clone(),
            perf: self.perf.clone(),
            source: None,
        }
    }
}

fn prefix_mismatch_err(expected: usize, changed: FeatureReplayRange) -> String {
    format!("part prefix {expected}, change {changed:?}: expected an unchanged complete prefix")
}

fn candidate_replay_end(candidate: &DocumentSnapshot) -> Result<usize, String> {
    candidate
        .part_replay_range()
        .map(|range| range.end)
        .map_err(|e| e.to_string())
}

fn changed_tail_range(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
) -> Result<FeatureReplayRange, String> {
    source
        .part_replay_change(candidate)
        .ok_or_else(|| "part prefix: expected a changed tail".into())
}
