// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Modify Copy Object features during ordered part replay (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::feature::{
    FeatureId,
    copy_object::{CopyObjectDefinition, CopyObjectMethod},
};
use std::collections::BTreeSet;

type CopyFailure = PartFeatureFailure<crate::kernel::EvaluationFailure>;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_copy_object(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &CopyObjectDefinition,
    ) -> Result<(), CopyFailure> {
        let (source_slots, seen) = self.resolve_copy_sources(backend, definition)?;
        let target_slot = self.resolve_copy_target(backend, definition, &seen)?;
        let sources = self.load_bodies(&source_slots, "copy object source slot")?;
        let target = target_slot
            .map(|s| self.require_body(s, "copy object target slot"))
            .transpose()?;
        let result =
            backend.evaluate_copy_object(feature, &sources, target, definition.resolve())?;
        self.commit_copy_object(backend, feature, definition, target_slot, result)?;
        if definition.delete_original() {
            self.retire_slots(source_slots);
        }
        Ok(())
    }

    fn resolve_copy_sources(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &CopyObjectDefinition,
    ) -> Result<(Vec<BodySlot>, BTreeSet<BodySlot>), CopyFailure> {
        let mut seen = BTreeSet::new();
        let pairs = definition
            .source_body_ids()
            .iter()
            .copied()
            .zip(definition.source_bodies().iter().map(Vec::as_slice));
        let slots =
            self.resolve_distinct_slots(backend, pairs, &mut seen, "copy object source slot")?;
        Ok((slots, seen))
    }

    fn resolve_copy_target(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &CopyObjectDefinition,
        seen: &BTreeSet<BodySlot>,
    ) -> Result<Option<BodySlot>, CopyFailure> {
        if !matches!(definition.method(), CopyObjectMethod::JoinExisting) {
            return Ok(None);
        }
        let (src, key) = require_copy_target_ref(definition)?;
        let slot = self.resolve_slot(backend, src, key)?;
        if seen.contains(&slot) {
            return Err(PartFeatureFailure::BodyReference(format!(
                "copy object target slot {slot:?}: expected a target body distinct from sources"
            )));
        }
        Ok(Some(slot))
    }

    fn commit_copy_object(
        &mut self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &CopyObjectDefinition,
        target_slot: Option<BodySlot>,
        result: crate::kernel::NamedSolid,
    ) -> Result<(), CopyFailure> {
        let Some(slot) = target_slot else {
            return self.register_single_body(feature, result);
        };
        if let Some(target_key) = definition.existing_target() {
            backend
                .verify_body_reference(&result, target_key)
                .map_err(PartFeatureFailure::BodyReference)?;
        }
        self.commit_replaced_body(slot, feature, result)
    }
}

fn require_copy_target_ref(
    definition: &CopyObjectDefinition,
) -> Result<(FeatureId, &[u8]), CopyFailure> {
    definition
        .existing_target_source()
        .zip(definition.existing_target())
        .ok_or_else(|| {
            PartFeatureFailure::BodyReference(
                "copy object JoinExisting: expected an existing target body".into(),
            )
        })
}
