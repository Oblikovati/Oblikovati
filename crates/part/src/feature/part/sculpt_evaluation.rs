// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Sculpt features during ordered Part replay (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::feature::{FeatureId, sculpt::SculptDefinition};
use std::collections::BTreeSet;

type SculptFailure = PartFeatureFailure<crate::kernel::EvaluationFailure>;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_sculpt(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SculptDefinition,
    ) -> Result<(), SculptFailure> {
        let surface_slots = self.resolve_sculpt_surface_slots(backend, definition)?;
        let target_slot = self.resolve_sculpt_target_slot(backend, definition)?;
        let target = self.require_opt_body(target_slot, "sculpt target solid slot")?;
        let surfaces = self.load_bodies(&surface_slots, "sculpt surface slot")?;
        let res = backend.evaluate_sculpt(feature, target, &surfaces, definition.resolve())?;
        self.retire_slots(surface_slots);
        self.commit_sculpt_result(
            backend,
            feature,
            definition.target_solid(),
            target_slot,
            res,
        )
    }

    fn resolve_sculpt_surface_slots(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &SculptDefinition,
    ) -> Result<Vec<BodySlot>, SculptFailure> {
        let mut seen = BTreeSet::new();
        let pairs = definition
            .surface_sources()
            .iter()
            .copied()
            .zip(definition.surfaces().iter().map(|e| e.body.as_slice()));
        self.resolve_distinct_slots(backend, pairs, &mut seen, "sculpt surface slot")
    }

    fn resolve_sculpt_target_slot(
        &self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &SculptDefinition,
    ) -> Result<Option<BodySlot>, SculptFailure> {
        match (definition.target_solid_source(), definition.target_solid()) {
            (Some(source), Some(key)) => self.resolve_slot(backend, source, key).map(Some),
            _ => Ok(None),
        }
    }

    fn commit_sculpt_result(
        &mut self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        target_key: Option<&[u8]>,
        target_slot: Option<BodySlot>,
        result: Option<crate::kernel::NamedSolid>,
    ) -> Result<(), SculptFailure> {
        match (target_slot, result) {
            (Some(slot), Some(body)) => {
                self.replace_sculpt_target(backend, feature, target_key, slot, body)
            }
            (Some(slot), None) => {
                self.retire_slots([slot]);
                Ok(())
            }
            (None, Some(body)) => self.register_single_body(feature, body),
            (None, None) => Ok(()),
        }
    }

    fn replace_sculpt_target(
        &mut self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        target_key: Option<&[u8]>,
        slot: BodySlot,
        body: crate::kernel::NamedSolid,
    ) -> Result<(), SculptFailure> {
        if let Some(key) = target_key {
            backend
                .verify_body_reference(&body, key)
                .map_err(PartFeatureFailure::BodyReference)?;
        }
        self.commit_replaced_body(slot, feature, body)
    }
}
