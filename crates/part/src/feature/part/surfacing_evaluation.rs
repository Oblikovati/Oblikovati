// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate first-class `Surfacing` features during ordered part replay (M49 Step 2, #4251, #4261).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::{
    feature::{
        FeatureId,
        surfacing_feature::{ResolvedSurfacingFeature, SurfacingFeatureDefinition},
    },
    history::DocumentSnapshot,
};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_surfacing_feature(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SurfacingFeatureDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let resolved = match definition.resolve_with_snapshot(snapshot, Some(feature)) {
            Ok(operation) => ResolvedSurfacingFeature {
                operation,
                mesh_options: definition.mesh_options(),
                boundary_options: definition.boundary_options().cloned(),
            },
            Err(_) => definition.resolve(),
        };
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
        let target_id = if let Some(fid) = definition.in_place_target_feature_id() {
            (fid != feature).then_some(fid)?
        } else {
            let target_name = definition.in_place_target_feature_name()?;
            snapshot
                .work_geometry
                .features()
                .iter()
                .find(|record| record.id() != feature && record.name() == target_name)
                .map(|record| record.id())?
        };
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
