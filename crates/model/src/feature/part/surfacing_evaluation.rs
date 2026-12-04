// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate first-class `Surfacing` features during ordered part replay (M49 Step 2, #4251, #4261).
use super::{
    PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure, body_lineage::BodySlot,
};
use crate::{
    feature::{
        FeatureId,
        surfacing_feature::{
            SurfacingFeatureDefinition, SurfacingOperation,
            inputs::resolve_surface_body_ref_before,
        },
    },
    history::DocumentSnapshot,
};

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_surfacing_feature<
        B: PartFeatureEvaluator<Body = Body, Failure = Failure>,
    >(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &SurfacingFeatureDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let mut resolved = definition.resolve();
        if let SurfacingOperation::TrimSurface {
            base_body: slot @ None,
            ..
        } = &mut resolved.operation
            && let Some(surf_ref) = definition
                .input_refs()
                .body_refs
                .first()
                .or_else(|| definition.input_refs().face_refs.first())
            && let Ok((_, Some(prior_body))) =
                resolve_surface_body_ref_before(snapshot, surf_ref, Some(feature))
        {
            *slot = Some(Box::new(prior_body));
        }
        let result = backend.evaluate_surfacing_feature(feature, resolved)?;
        if let Some(target_slot) =
            self.resolve_in_place_surfacing_target(snapshot, feature, definition)
        {
            return self.commit_replaced_body(target_slot, feature, result);
        }
        self.body_lineage
            .register(feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.insert(feature.into(), result);
        Ok(())
    }

    fn resolve_in_place_surfacing_target(
        &self,
        snapshot: &DocumentSnapshot,
        feature: FeatureId,
        definition: &SurfacingFeatureDefinition,
    ) -> Option<BodySlot> {
        let target_name = definition.in_place_target_feature_name()?;
        let target_id = snapshot
            .work_geometry
            .features()
            .iter()
            .find(|record| record.id() != feature && record.name() == target_name)
            .map(|record| record.id())?;
        let mut live_slots = self
            .body_lineage
            .candidates(target_id)
            .filter(|slot| self.bodies.contains_key(slot));
        let slot = live_slots.next()?;
        if live_slots.next().is_some() {
            return None;
        }
        Some(slot)
    }
}
