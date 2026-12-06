// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Direct Edit features by replacing the target solid in lineage order (#3918).
use super::{
    PartFeatureEvaluation, PartFeatureFailure,
    body_resolution::resolve_body_slot,
};
use crate::feature::{FeatureId, direct_edit::DirectEditDefinition};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_direct_edit(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &DirectEditDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slot = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            definition.body_source(),
            definition.body(),
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        let before = self.bodies.get(&slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "direct edit slot {slot:?}: expected a current body"
            ))
        })?;
        let result = backend.evaluate_direct_edit(feature, before, definition.resolve())?;
        backend
            .verify_body_reference(&result, definition.body())
            .map_err(PartFeatureFailure::BodyReference)?;
        self.commit_replaced_body(slot, feature, result)
    }
}
