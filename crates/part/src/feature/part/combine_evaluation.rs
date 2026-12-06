// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate multi-body Part Modify Combine features with optional tool-body retention (#3918).
use super::{
    PartFeatureEvaluation, PartFeatureFailure,
    body_resolution::resolve_body_slot,
};
use crate::feature::{FeatureId, combine::CombineDefinition};
use std::collections::BTreeSet;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_combine(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &CombineDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let base_slot = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            definition.base_source(),
            definition.base_body(),
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        let mut seen = BTreeSet::new();
        seen.insert(base_slot);
        let mut tool_slots = Vec::with_capacity(definition.tool_bodies().len());
        for (&source, key) in definition
            .tool_sources()
            .iter()
            .zip(definition.tool_bodies())
        {
            let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
                .map_err(PartFeatureFailure::BodyReference)?;
            if !seen.insert(slot) {
                return Err(PartFeatureFailure::BodyReference(format!(
                    "combine tool slot {slot:?}: expected distinct tool bodies separate from base"
                )));
            }
            tool_slots.push(slot);
        }
        let base = self.bodies.get(&base_slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "combine base slot {base_slot:?}: expected a current body"
            ))
        })?;
        let mut tools = Vec::with_capacity(tool_slots.len());
        for &slot in &tool_slots {
            let body = self.bodies.get(&slot).ok_or_else(|| {
                PartFeatureFailure::BodyReference(format!(
                    "combine tool slot {slot:?}: expected a current body"
                ))
            })?;
            tools.push(body);
        }
        let result = backend.evaluate_combine(feature, base, &tools, definition.resolve())?;
        backend
            .verify_body_reference(&result, definition.base_body())
            .map_err(PartFeatureFailure::BodyReference)?;
        self.commit_replaced_body(base_slot, feature, result)?;
        if !definition.keep_toolbodies() {
            for slot in tool_slots {
                self.bodies.remove(&slot);
                self.body_lineage.retire(slot);
            }
        }
        Ok(())
    }
}
