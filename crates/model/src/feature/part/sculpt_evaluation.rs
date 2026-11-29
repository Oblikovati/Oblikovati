// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Sculpt features during ordered Part replay (#3918).
use super::{
    PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure,
    body_resolution::resolve_body_slot,
};
use crate::feature::{FeatureId, sculpt::SculptDefinition};
use std::collections::BTreeSet;

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_sculpt<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        backend: &mut B,
        feature: FeatureId,
        definition: &SculptDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let mut seen = BTreeSet::new();
        let mut surface_slots = Vec::with_capacity(definition.surfaces().len());
        for (&source, entry) in definition
            .surface_sources()
            .iter()
            .zip(definition.surfaces())
        {
            let slot = resolve_body_slot(
                &self.bodies,
                &self.body_lineage,
                backend,
                source,
                &entry.body,
            )
            .map_err(PartFeatureFailure::BodyReference)?;
            if !seen.insert(slot) {
                return Err(PartFeatureFailure::BodyReference(format!(
                    "sculpt surface slot {slot:?}: expected distinct bounding surfaces"
                )));
            }
            surface_slots.push(slot);
        }
        let target_slot = match (definition.target_solid_source(), definition.target_solid()) {
            (Some(source), Some(key)) => Some(
                resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
                    .map_err(PartFeatureFailure::BodyReference)?,
            ),
            _ => None,
        };
        let target_body = match target_slot {
            Some(slot) => Some(self.bodies.get(&slot).ok_or_else(|| {
                PartFeatureFailure::BodyReference(format!(
                    "sculpt target solid slot {slot:?}: expected an active solid body"
                ))
            })?),
            None => None,
        };
        let mut surfaces = Vec::with_capacity(surface_slots.len());
        for &slot in &surface_slots {
            let body = self.bodies.get(&slot).ok_or_else(|| {
                PartFeatureFailure::BodyReference(format!(
                    "sculpt surface slot {slot:?}: expected an active surface body"
                ))
            })?;
            surfaces.push(body);
        }
        let result =
            backend.evaluate_sculpt(feature, target_body, &surfaces, definition.resolve())?;
        for slot in surface_slots {
            self.bodies.remove(&slot);
            self.body_lineage.retire(slot);
        }
        match (target_slot, result) {
            (Some(slot), Some(body)) => {
                if let Some(key) = definition.target_solid() {
                    backend
                        .verify_body_reference(&body, key)
                        .map_err(PartFeatureFailure::BodyReference)?;
                }
                self.body_lineage
                    .replace(slot, feature)
                    .map_err(PartFeatureFailure::BodyReference)?;
                self.bodies.remove(&slot);
                self.bodies.insert(feature.into(), body);
            }
            (Some(slot), None) => {
                // Completed empty Sculpt removal consumes the target solid without error.
                self.bodies.remove(&slot);
                self.body_lineage.retire(slot);
            }
            (None, Some(body)) => {
                self.body_lineage
                    .register(feature)
                    .map_err(PartFeatureFailure::BodyReference)?;
                self.bodies.insert(feature.into(), body);
            }
            (None, None) => {}
        }
        Ok(())
    }
}
