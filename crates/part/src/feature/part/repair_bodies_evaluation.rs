// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Repair Bodies features during ordered part replay (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure};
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
        let slot =
            self.resolve_slot(backend, definition.body_source(), definition.source_body())?;
        let target = self.require_body(slot, "repair bodies target slot")?;
        let input = ResolvedRepairBodies {
            operations: definition.operations().to_vec(),
        };
        let result = backend.evaluate_repair_bodies(feature, target, input)?;
        backend
            .verify_body_reference(&result, definition.source_body())
            .map_err(PartFeatureFailure::BodyReference)?;
        self.commit_replaced_body(slot, feature, result)
    }
}
