// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate first-class `Surfacing` features during ordered part replay (M49 Step 2, #4251, #4261).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::{
    feature::{
        FeatureId,
        surfacing_feature::{
            LiveInputs, SurfacingFeatureDefinition, SurfacingGeometryRef, edge_identity, edge_nurbs,
        },
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};
use std::borrow::Cow;

type SurfacingFailure = PartFeatureFailure<EvaluationFailure>;

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn evaluate_surfacing_feature(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SurfacingFeatureDefinition,
    ) -> Result<(), SurfacingFailure> {
        let sources = self.with_live_inputs(snapshot, backend, feature, definition);
        let resolved = definition.resolve_full_with_snapshot(sources.as_ref(), Some(feature));
        let resolved = resolved.unwrap_or_else(|_| definition.resolve());
        let target = self.resolve_in_place_surfacing_target(snapshot, feature, definition);
        let made = backend.evaluate_surfacing_feature(feature, resolved);
        if made.is_err() && target.is_none() {
            self.keep_accepted_shape(backend, feature, definition)?;
        }
        match target {
            Some(slot) => self.commit_replaced_body(slot, feature, made?),
            None => self.register_single_body(feature, made?),
        }
    }

    /// A feature that fails with its moved inputs keeps the shape that the user accepted; its
    /// failure stays in the health. The definition holds the inputs of that shape, so the result
    /// does not depend on earlier replays.
    fn keep_accepted_shape(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SurfacingFeatureDefinition,
    ) -> Result<(), SurfacingFailure> {
        match backend.evaluate_surfacing_feature(feature, definition.resolve()) {
            Ok(accepted) => self.register_single_body(feature, accepted),
            Err(_) => Ok(()),
        }
    }

    /// The inputs that an evaluation read, with the curves that `reader` follows on the current
    /// bodies.
    ///
    /// # Example
    /// ```ignore
    /// let inputs = evaluation.live_inputs_for((scope, document), None, [&reference]);
    /// ```
    pub(crate) fn live_inputs_for<'a>(
        &self,
        place: (&DocumentEditHistory, DocumentGuid),
        reader: Option<FeatureId>,
        references: impl IntoIterator<Item = &'a SurfacingGeometryRef>,
    ) -> LiveInputs {
        let mut inputs = self.live_inputs.clone();
        for (feature, key) in references.into_iter().filter_map(edge_identity) {
            let slots = self.body_lineage.candidates(feature);
            let mut bodies = slots.filter_map(|slot| self.bodies.get(&slot));
            if let Some(curve) = bodies.find_map(|body| edge_nurbs(body, place, &key)) {
                inputs.set_edge(reader, (feature, key), curve);
            }
        }
        inputs
    }

    fn with_live_inputs<'a>(
        &mut self,
        snapshot: &'a DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SurfacingFeatureDefinition,
    ) -> Cow<'a, DocumentSnapshot> {
        let place = (backend.history, backend.document);
        self.live_inputs = self.live_inputs_for(place, Some(feature), definition.edge_references());
        if self.live_inputs.is_empty() {
            return Cow::Borrowed(snapshot);
        }
        let mut sources = snapshot.clone();
        sources.live_inputs = self.live_inputs.clone();
        Cow::Owned(sources)
    }

    fn resolve_in_place_surfacing_target(
        &self,
        snapshot: &DocumentSnapshot,
        feature: FeatureId,
        definition: &SurfacingFeatureDefinition,
    ) -> Option<BodySlot> {
        let target_id = in_place_target_id(snapshot, feature, definition)?;
        let target = snapshot.work_geometry.get(target_id).ok()?;
        if !definition.can_replace(target.definition()) {
            return None;
        }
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
