// SPDX-License-Identifier: GPL-2.0-only
//! Validate named Finish inputs and update body finish appearance lineage (#3918).
use super::{PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure};
use crate::feature::{FeatureId, finish::FinishDefinition};

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_finish<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        backend: &mut B,
        feature: FeatureId,
        definition: &FinishDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let input = definition
            .resolve()
            .map_err(PartFeatureFailure::FinishInput)?;
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "finish ",
            |backend, before| backend.evaluate_finish(feature, before, input),
        )
    }
}
