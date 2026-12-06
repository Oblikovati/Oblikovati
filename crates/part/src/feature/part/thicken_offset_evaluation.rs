// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Modify Thicken/Offset features (solid NewSolid/Boolean and surface OffsetSrf, #3918).
use super::{
    PartFeatureEvaluation, PartFeatureFailure,
    body_resolution::resolve_body_slot,
};
use crate::feature::{FeatureId, thicken_offset::ThickenOffsetDefinition};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_thicken_offset(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &ThickenOffsetDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let target_slot = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            definition.body_source(),
            definition.target_body(),
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        let target = self.bodies.get(&target_slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "thicken/offset target slot {target_slot:?}: expected an active body"
            ))
        })?;
        let result = backend.evaluate_thicken_offset(feature, target, definition.resolve())?;
        if definition.replaces_target_body() {
            backend
                .verify_body_reference(&result, definition.target_body())
                .map_err(PartFeatureFailure::BodyReference)?;
            self.commit_replaced_body(target_slot, feature, result)?;
        } else {
            self.body_lineage
                .register(feature)
                .map_err(PartFeatureFailure::BodyReference)?;
            self.bodies.insert(feature.into(), result);
        }
        Ok(())
    }
}
