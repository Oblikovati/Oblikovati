// SPDX-License-Identifier: GPL-2.0-only
//! Validate named Delete Face inputs before replacing a current body (#3918).
use super::{PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure};
use crate::feature::{FeatureId, delete_face::DeleteFaceDefinition};

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_delete_face<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        backend: &mut B,
        feature: FeatureId,
        definition: &DeleteFaceDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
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
