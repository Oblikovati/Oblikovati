// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Repair Bodies features during ordered part replay (#3918).
use super::{
    PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure,
    body_resolution::resolve_body_slot,
};
use crate::feature::{
    FeatureId,
    repair_bodies::{RepairBodiesDefinition, ResolvedRepairBodies},
};

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_repair_bodies<
        B: PartFeatureEvaluator<Body = Body, Failure = Failure>,
    >(
        &mut self,
        backend: &mut B,
        feature: FeatureId,
        definition: &RepairBodiesDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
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
        self.body_lineage
            .replace(target_slot, feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.remove(&target_slot);
        self.bodies.insert(feature.into(), result);
        Ok(())
    }
}
