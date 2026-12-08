// SPDX-License-Identifier: GPL-2.0-only
//! Validate named Delete Face inputs before replacing a current body (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::feature::{FeatureId, delete_face::DeleteFaceDefinition};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_delete_face(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &DeleteFaceDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition
            .resolve()
            .map_err(PartFeatureFailure::DeleteFaceInput)?;
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "delete face ",
            |backend, before| backend.evaluate_delete_face(feature, before, input),
        )
    }
}
