// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Modify Copy Object features during ordered part replay (#3918).
use super::{
    PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure,
    body_resolution::resolve_body_slot,
};
use crate::feature::{
    FeatureId,
    copy_object::{CopyObjectDefinition, CopyObjectMethod},
};
use std::collections::BTreeSet;

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_copy_object<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        backend: &mut B,
        feature: FeatureId,
        definition: &CopyObjectDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let mut seen = BTreeSet::new();
        let mut source_slots = Vec::with_capacity(definition.source_bodies().len());
        for (&producer, key) in definition
            .source_body_ids()
            .iter()
            .zip(definition.source_bodies())
        {
            let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, producer, key)
                .map_err(PartFeatureFailure::BodyReference)?;
            if !seen.insert(slot) {
                return Err(PartFeatureFailure::BodyReference(format!(
                    "copy object source slot {slot:?}: expected distinct selected bodies"
                )));
            }
            source_slots.push(slot);
        }

        let target_slot = match (
            definition.method(),
            definition.existing_target_source(),
            definition.existing_target(),
        ) {
            (CopyObjectMethod::JoinExisting, Some(target_source), Some(target_key)) => {
                let slot = resolve_body_slot(
                    &self.bodies,
                    &self.body_lineage,
                    backend,
                    target_source,
                    target_key,
                )
                .map_err(PartFeatureFailure::BodyReference)?;
                if seen.contains(&slot) {
                    return Err(PartFeatureFailure::BodyReference(format!(
                        "copy object target slot {slot:?}: expected a target body distinct from sources"
                    )));
                }
                Some(slot)
            }
            (CopyObjectMethod::JoinExisting, _, _) => {
                return Err(PartFeatureFailure::BodyReference(
                    "copy object JoinExisting: expected an existing target body".into(),
                ));
            }
            (CopyObjectMethod::CreateObject, _, _) => None,
        };

        let mut sources = Vec::with_capacity(source_slots.len());
        for &slot in &source_slots {
            let body = self.bodies.get(&slot).ok_or_else(|| {
                PartFeatureFailure::BodyReference(format!(
                    "copy object source slot {slot:?}: expected a current body"
                ))
            })?;
            sources.push(body);
        }
        let target_body = match target_slot {
            Some(slot) => Some(self.bodies.get(&slot).ok_or_else(|| {
                PartFeatureFailure::BodyReference(format!(
                    "copy object target slot {slot:?}: expected a current target body"
                ))
            })?),
            None => None,
        };

        let result =
            backend.evaluate_copy_object(feature, &sources, target_body, definition.resolve())?;

        if let Some(slot) = target_slot {
            if let Some(target_key) = definition.existing_target() {
                backend
                    .verify_body_reference(&result, target_key)
                    .map_err(PartFeatureFailure::BodyReference)?;
            }
            self.body_lineage
                .replace(slot, feature)
                .map_err(PartFeatureFailure::BodyReference)?;
            self.bodies.remove(&slot);
            self.bodies.insert(feature.into(), result);
        } else {
            self.body_lineage
                .register(feature)
                .map_err(PartFeatureFailure::BodyReference)?;
            self.bodies.insert(feature.into(), result);
        }

        if definition.delete_original() {
            for slot in source_slots {
                self.bodies.remove(&slot);
                self.body_lineage.retire(slot);
            }
        }
        Ok(())
    }
}
