// SPDX-License-Identifier: GPL-2.0-only
//! Validate named iMate inputs and preserve body lineage (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::feature::{FeatureId, imate::IMateDefinition};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_imate(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &IMateDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition
            .resolve()
            .map_err(PartFeatureFailure::IMateInput)?;
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "iMate ",
            |backend, before| backend.evaluate_imate(feature, before, input),
        )
    }
}
