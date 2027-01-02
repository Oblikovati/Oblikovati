// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate multi-body Part Modify Combine features with optional tool-body retention (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::feature::{FeatureId, combine::CombineDefinition};
use std::collections::BTreeSet;

type CombineFailure = PartFeatureFailure<crate::kernel::EvaluationFailure>;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_combine(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &CombineDefinition,
    ) -> Result<(), CombineFailure> {
        let base_slot =
            self.resolve_slot(backend, definition.base_source(), definition.base_body())?;
        let tool_slots = self.resolve_combine_tools(backend, definition, base_slot)?;
        let base = self.require_body(base_slot, "combine base slot")?;
        let tools = self.load_bodies(&tool_slots, "combine tool slot")?;
        let res = backend.evaluate_combine(feature, base, &tools, definition.resolve())?;
        self.accept_body_replacements(backend, feature, base_slot, definition.base_body(), res)?;
        if !definition.keep_toolbodies() {
            self.retire_slots(tool_slots);
        }
        Ok(())
    }

    fn resolve_combine_tools(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &CombineDefinition,
        base_slot: BodySlot,
    ) -> Result<Vec<BodySlot>, CombineFailure> {
        let mut seen = BTreeSet::from([base_slot]);
        let pairs = definition
            .tool_sources()
            .iter()
            .copied()
            .zip(definition.tool_bodies().iter().map(Vec::as_slice));
        self.resolve_distinct_slots(backend, pairs, &mut seen, "combine tool slot")
    }
}
