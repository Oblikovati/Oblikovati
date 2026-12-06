// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig bridge connecting legacy `DocumentSnapshot`/`DocumentEditHistory`
//! to `oblikovati-part`'s `PartEvalSource`, `PartEvalSnapshot`, and `PartHistoryOwner`.

use super::{DocumentEditHistory, DocumentSnapshot};
use crate::feature::{
    FeatureReplayRange,
    part::{
        PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureProgramError,
        PartReplayCheckpoints,
    },
};
use oblikovati_part::legacy::eval_source::{
    PartEvalSnapshot, PartEvalSource, PartHistoryOwner, SketchSolveLimits,
};
use oblikovati_solve::nonlinear::SolveOptions;

fn to_limits(options: SolveOptions) -> SketchSolveLimits {
    SketchSolveLimits {
        max_iterations: options.max_iterations,
        max_trial_steps: options.max_trial_steps,
        relative_tolerance: options.relative_tolerance,
        rank_tolerance: options.rank_tolerance,
    }
}

impl PartEvalSource for DocumentSnapshot {
    fn parameters(&self) -> &crate::parameter::ParameterCollection<u64> {
        &self.parameters
    }

    fn sketches(&self) -> &crate::document_sketch::DocumentSketches {
        &self.sketches
    }

    fn work_geometry(
        &self,
    ) -> &crate::feature::FeatureSequence<crate::feature::work_geometry::WorkGeometryDefinition>
    {
        &self.work_geometry
    }

    fn model_states(&self) -> Option<&crate::model_state::ModelStateMembers> {
        self.model_states.as_ref()
    }

    fn ipart_factory(&self) -> Option<&crate::ipart_factory::IpartFactory> {
        self.ipart_factory.as_ref()
    }
}

impl PartHistoryOwner for DocumentEditHistory {
    fn current_part_snapshot(&self) -> PartEvalSnapshot {
        self.snapshot().to_part_eval_snapshot()
    }
}

impl oblikovati_part::legacy::eval_source::PartPreparedCandidate for super::PreparedPrivateEdit<'_> {
    fn candidate_part_snapshot(&self) -> PartEvalSnapshot {
        self.snapshot().to_part_eval_snapshot()
    }
}

impl oblikovati_part::legacy::eval_source::PartPreparedCandidate
    for super::PreparedDependentRefresh<'_>
{
    fn candidate_part_snapshot(&self) -> PartEvalSnapshot {
        self.snapshot().to_part_eval_snapshot()
    }
}

impl DocumentSnapshot {
    /// Convert `oblikovati-solve` options to `oblikovati-part` scalar limits.
    pub fn part_solve_limits(options: SolveOptions) -> SketchSolveLimits {
        to_limits(options)
    }

    /// Reconstruct a minimal `DocumentSnapshot` carrying the evaluated part inputs.
    pub fn from_part_eval_snapshot(part: &PartEvalSnapshot) -> Self {
        Self {
            assembly: None,
            drawing: None,
            model_states: part.model_states.clone(),
            ipart_factory: part.ipart_factory.clone(),
            body_names: std::collections::BTreeMap::new(),
            origin_visibility: Default::default(),
            export_objects: std::collections::BTreeMap::new(),
            design_views: Vec::new(),
            part_design_views: None,
            work_geometry: part.work_geometry.clone(),
            assets: Default::default(),
            sketch_settings: None,
            sketches: part.sketches.clone(),
            attributes: Default::default(),
            attachments: Default::default(),
            interests: Default::default(),
            resources: std::collections::BTreeMap::new(),
            parameters: part.parameters.clone(),
            properties: Default::default(),
        }
    }

    /// Project this snapshot into an owned `PartEvalSnapshot` for `oblikovati-part` evaluators.
    pub fn part_eval_snapshot(&self) -> PartEvalSnapshot {
        self.to_part_eval_snapshot()
    }

    /// Evaluate ordered part features once.
    pub fn evaluate_part_features<B: PartFeatureEvaluator>(
        &self,
        backend: &mut B,
    ) -> Result<PartFeatureEvaluation<B::Body, B::Failure>, PartFeatureProgramError> {
        self.to_part_eval_snapshot().evaluate_part_features(backend)
    }

    /// Evaluate ordered part features with cancellation checks.
    pub fn evaluate_part_features_cancellable<B: PartFeatureEvaluator>(
        &self,
        backend: &mut B,
        cancelled: impl FnMut() -> bool,
    ) -> Result<PartFeatureEvaluation<B::Body, B::Failure>, PartFeatureProgramError> {
        self.to_part_eval_snapshot()
            .evaluate_part_features_cancellable(backend, cancelled)
    }

    /// Recompute sketches and part features together in program order.
    pub fn recompute_part_with_sketches<B: PartFeatureEvaluator>(
        &self,
        backend: &mut B,
        options: SolveOptions,
    ) -> Result<
        (
            PartFeatureEvaluation<B::Body, B::Failure>,
            crate::document_sketch::DocumentSketches,
        ),
        PartFeatureProgramError,
    > {
        self.to_part_eval_snapshot()
            .recompute_part_with_sketches(backend, to_limits(options))
    }

    /// Recompute sketches and part features with cancellation checks.
    pub fn recompute_part_with_sketches_cancellable<B: PartFeatureEvaluator>(
        &self,
        backend: &mut B,
        options: SolveOptions,
        cancelled: impl FnMut() -> bool,
    ) -> Result<
        (
            PartFeatureEvaluation<B::Body, B::Failure>,
            crate::document_sketch::DocumentSketches,
        ),
        PartFeatureProgramError,
    > {
        self.to_part_eval_snapshot()
            .recompute_part_with_sketches_cancellable(backend, to_limits(options), cancelled)
    }

    /// Evaluate once and retain each ordered feature checkpoint prefix.
    pub fn evaluate_part_with_checkpoints<B: PartFeatureEvaluator>(
        &self,
        backend: &mut B,
    ) -> Result<PartReplayCheckpoints<B::Body, B::Failure>, PartFeatureProgramError>
    where
        B::Body: Clone,
        B::Failure: Clone,
    {
        self.to_part_eval_snapshot()
            .evaluate_part_with_checkpoints(backend)
    }

    /// Evaluate with checkpoints and cancellation checks.
    pub fn evaluate_part_with_checkpoints_cancellable<B: PartFeatureEvaluator>(
        &self,
        backend: &mut B,
        cancelled: impl FnMut() -> bool,
    ) -> Result<PartReplayCheckpoints<B::Body, B::Failure>, PartFeatureProgramError>
    where
        B::Body: Clone,
        B::Failure: Clone,
    {
        self.to_part_eval_snapshot()
            .evaluate_part_with_checkpoints_cancellable(backend, cancelled)
    }

    /// Recompute sketches and checkpoints together with cancellation checks.
    pub fn recompute_part_with_checkpoints_cancellable<B: PartFeatureEvaluator>(
        &self,
        backend: &mut B,
        options: SolveOptions,
        cancelled: impl FnMut() -> bool,
    ) -> Result<
        (
            PartReplayCheckpoints<B::Body, B::Failure>,
            crate::document_sketch::DocumentSketches,
        ),
        PartFeatureProgramError,
    >
    where
        B::Body: Clone,
        B::Failure: Clone,
    {
        self.to_part_eval_snapshot()
            .recompute_part_with_checkpoints_cancellable(backend, to_limits(options), cancelled)
    }

    /// Validate all prism feature read footprints.
    pub fn validate_prism_reads(&self) -> Result<(), PartFeatureProgramError> {
        self.to_part_eval_snapshot().validate_prism_reads()
    }

    /// Refresh prism feature read footprints in place.
    pub fn refresh_prism_reads(&mut self) -> Result<(), PartFeatureProgramError> {
        let mut snap = self.to_part_eval_snapshot();
        snap.refresh_prism_reads()?;
        self.work_geometry = snap.work_geometry;
        Ok(())
    }

    /// Locate the earliest potentially changed part input relative to `candidate`.
    pub fn part_replay_change(&self, candidate: &Self) -> Option<FeatureReplayRange> {
        self.to_part_eval_snapshot()
            .part_replay_change(&candidate.to_part_eval_snapshot())
    }

    /// Check whether this document requires named part replay to resolve face-hosted sketches.
    pub fn requires_named_part_replay(&self) -> bool {
        self.to_part_eval_snapshot().requires_named_part_replay()
    }
}
