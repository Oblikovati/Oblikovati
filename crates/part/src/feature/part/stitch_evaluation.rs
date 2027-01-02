// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Stitch features across two or more selected surface bodies (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::feature::{FeatureId, stitch::StitchDefinition};
use std::collections::BTreeSet;

type StitchFailure = PartFeatureFailure<crate::kernel::EvaluationFailure>;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_stitch(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &StitchDefinition,
    ) -> Result<(), StitchFailure> {
        let slots = self.resolve_stitch_slots(backend, definition)?;
        let surfaces = self.load_bodies(&slots, "stitch surface slot")?;
        let result = backend.evaluate_stitch(feature, &surfaces, definition.resolve())?;
        if !definition.options().keep_originals {
            self.retire_slots(slots);
        }
        self.register_single_body(feature, result)
    }

    fn resolve_stitch_slots(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &StitchDefinition,
    ) -> Result<Vec<BodySlot>, StitchFailure> {
        let mut seen = BTreeSet::new();
        let pairs = definition
            .surface_sources()
            .iter()
            .copied()
            .zip(definition.surfaces().iter().map(Vec::as_slice));
        self.resolve_distinct_slots(backend, pairs, &mut seen, "stitch surface slot")
    }
}
