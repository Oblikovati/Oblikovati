// SPDX-License-Identifier: GPL-2.0-only
//! Validate named Replace Face inputs and resolve replacement face bodies before replacing a current body (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::feature::{FeatureId, replace_face::ReplaceFaceDefinition};

type ReplaceFailure = PartFeatureFailure<crate::kernel::EvaluationFailure>;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_replace_face(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &ReplaceFaceDefinition,
    ) -> Result<(), ReplaceFailure> {
        let input = definition
            .resolve()
            .map_err(PartFeatureFailure::ReplaceFaceInput)?;
        let slot = self.resolve_slot(backend, definition.body_source(), definition.body())?;
        let new_slots = self.resolve_replacement_face_slots(backend, definition)?;
        let before = self.require_body(slot, "replace face body slot")?;
        let new_bodies = self.load_bodies(&new_slots, "replace face replacement body slot")?;
        let result = backend.evaluate_replace_face(feature, before, &new_bodies, input)?;
        backend
            .verify_body_reference(&result, definition.body())
            .map_err(PartFeatureFailure::BodyReference)?;
        self.commit_replaced_body(slot, feature, result)
    }

    fn resolve_replacement_face_slots(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &ReplaceFaceDefinition,
    ) -> Result<Vec<BodySlot>, ReplaceFailure> {
        definition
            .new_face_body_sources()
            .iter()
            .zip(definition.new_faces())
            .map(|(&src, target)| self.resolve_slot(backend, src, &target.body))
            .collect()
    }
}
