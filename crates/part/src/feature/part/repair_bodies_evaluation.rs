// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Repair Bodies features during ordered part replay (#3918).
use super::{
    PartFeatureEvaluation, PartFeatureFailure,
    body_resolution::resolve_body_slot,
};
use crate::feature::{
    FeatureId,
    repair_bodies::{RepairBodiesDefinition, ResolvedRepairBodies},
};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_repair_bodies(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &RepairBodiesDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let target_slot = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            definition.body_source(),
            definition.source_body(),
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        let target = self.bodies.get(&target_slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "repair bodies target slot {target_slot:?}: expected an active base solid body"
            ))
        })?;
        let input = ResolvedRepairBodies {
            operations: definition.operations().to_vec(),
        };
        let result = backend.evaluate_repair_bodies(feature, target, input)?;
        backend
            .verify_body_reference(&result, definition.source_body())
            .map_err(PartFeatureFailure::BodyReference)?;
        self.commit_replaced_body(target_slot, feature, result)
    }
}
