// SPDX-License-Identifier: GPL-2.0-only
//! Validate named Finish inputs and update body finish appearance lineage (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::feature::{FeatureId, finish::FinishDefinition};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_finish(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &FinishDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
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
