// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Stitch features across two or more selected surface bodies (#3918).
use super::{
    PartFeatureEvaluation, PartFeatureFailure,
    body_resolution::resolve_body_slot,
};
use crate::feature::{FeatureId, stitch::StitchDefinition};
use std::collections::BTreeSet;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_stitch(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &StitchDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let mut seen = BTreeSet::new();
        let mut slots = Vec::with_capacity(definition.surfaces().len());
        for (&source, key) in definition
            .surface_sources()
            .iter()
            .zip(definition.surfaces())
        {
            let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
                .map_err(PartFeatureFailure::BodyReference)?;
            if !seen.insert(slot) {
                return Err(PartFeatureFailure::BodyReference(format!(
                    "stitch surface slot {slot:?}: expected distinct surface bodies"
                )));
            }
            slots.push(slot);
        }
        let mut surfaces = Vec::with_capacity(slots.len());
        for &slot in &slots {
            let body = self.bodies.get(&slot).ok_or_else(|| {
                PartFeatureFailure::BodyReference(format!(
                    "stitch surface slot {slot:?}: expected a current surface body"
                ))
            })?;
            surfaces.push(body);
        }
        let result = backend.evaluate_stitch(feature, &surfaces, definition.resolve())?;
        for slot in slots {
            self.bodies.remove(&slot);
            self.body_lineage.retire(slot);
        }
        self.body_lineage
            .register(feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.insert(feature.into(), result);
        Ok(())
    }
}
