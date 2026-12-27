// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate first-class `Surfacing` features during ordered part replay (M49 Step 2, #4251, #4261).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::{
    feature::{FeatureId, surfacing_feature::SurfacingFeatureDefinition},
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
        let resolved = definition
            .resolve_full_with_snapshot(snapshot, Some(feature))
            .unwrap_or_else(|_| definition.resolve());
        let result = backend.evaluate_surfacing_feature(feature, resolved)?;
        if let Some(slot) = self.resolve_in_place_surfacing_target(snapshot, feature, definition) {
            return self.commit_replaced_body(slot, feature, result);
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
        let target_id = in_place_target_id(snapshot, feature, definition)?;
        let mut live_slots = self
            .body_lineage
            .candidates(target_id)
            .filter(|slot| self.bodies.contains_key(slot));
        let slot = live_slots.next()?;
        live_slots.next().is_none().then_some(slot)
    }
}

fn in_place_target_id(
    snapshot: &DocumentSnapshot,
    feature: FeatureId,
    definition: &SurfacingFeatureDefinition,
) -> Option<FeatureId> {
    if let Some(fid) = definition.in_place_target_feature_id() {
        return (fid != feature).then_some(fid);
    }
    let target_name = definition.in_place_target_feature_name()?;
    snapshot
        .work_geometry
        .features()
        .iter()
        .find(|record| record.id() != feature && record.name() == target_name)
        .map(|record| record.id())
}
