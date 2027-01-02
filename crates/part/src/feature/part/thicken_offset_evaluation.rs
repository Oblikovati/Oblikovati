// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Modify Thicken/Offset features (solid NewSolid/Boolean and surface OffsetSrf, #3918).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::feature::{FeatureId, thicken_offset::ThickenOffsetDefinition};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_thicken_offset(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &ThickenOffsetDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slot =
            self.resolve_slot(backend, definition.body_source(), definition.target_body())?;
        let target = self.require_body(slot, "thicken/offset target slot")?;
        let result = backend.evaluate_thicken_offset(feature, target, definition.resolve())?;
        self.commit_thicken_offset(backend, feature, definition, slot, result)
    }

    fn commit_thicken_offset(
        &mut self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &ThickenOffsetDefinition,
        target_slot: super::body_lineage::BodySlot,
        result: crate::kernel::NamedSolid,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        if definition.replaces_target_body() {
            backend
                .verify_body_reference(&result, definition.target_body())
                .map_err(PartFeatureFailure::BodyReference)?;
            return self.commit_replaced_body(target_slot, feature, result);
        }
        self.register_single_body(feature, result)
    }
}
