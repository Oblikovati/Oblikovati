// SPDX-License-Identifier: GPL-2.0-only
//! Observe each completed feature boundary during ordered replay.
use super::evaluate::require_replay_current;
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure, PartFeatureProgramError,
};
use crate::feature::{FeatureHealthRecord, FeatureReplayController, FeatureReplayStep};
use crate::history::DocumentSnapshot;
use crate::kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator};
use std::borrow::Cow;

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn replay_observed(
        &mut self,
        snapshot: &mut Cow<'_, DocumentSnapshot>,
        backend: &mut PartKernelEvaluator<'_>,
        controller: &mut FeatureReplayController<
            '_,
            PartFeatureDefinition,
            PartFeatureFailure<EvaluationFailure>,
        >,
        options: Option<crate::eval_source::SketchSolveLimits>,
        cancelled: &mut impl FnMut() -> bool,
        observe: &mut impl FnMut(&Self, &[FeatureHealthRecord<PartFeatureFailure<EvaluationFailure>>]),
    ) -> Result<(), PartFeatureProgramError> {
        loop {
            require_replay_current(cancelled(), controller.records().len())?;
            let Some(step) = controller
                .advance()
                .map_err(PartFeatureProgramError::Reads)?
            else {
                return Ok(());
            };
            if let FeatureReplayStep::Evaluate(id) = step {
                self.refresh_sketch_references(snapshot, backend);
                if let Some(options) = options {
                    self.solve_feature_sketch(
                        snapshot,
                        id,
                        options,
                        controller.records().len(),
                        cancelled,
                    )?;
                }
                if snapshot
                    .sketches
                    .spatial_sketches()
                    .iter()
                    .any(|sk| !sk.planar_point_links().is_empty())
                {
                    let _ = snapshot
                        .to_mut()
                        .sketches
                        .recompute_spatial_planar_links(|placed| {
                            placed
                                .plane_with_axes(Some(&self.datums), &self.datums)
                                .map_err(|cause| cause.to_string())
                        });
                }
                let outcome = self.evaluate_entry_timed(snapshot, backend, id);
                controller
                    .record_result(id, outcome)
                    .map_err(PartFeatureProgramError::Reads)?;
            }
            observe(self, controller.records());
        }
    }
}
