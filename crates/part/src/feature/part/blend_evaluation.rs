// SPDX-License-Identifier: GPL-2.0-only
//! Validate isolated blend replacements before changing the current body set.
use super::{
    PartBlendKind, PartFeatureEvaluation, PartFeatureFailure,
    body_resolution::resolve_body_slot,
};
use crate::{
    feature::{FeatureId, chamfer::ChamferDefinition, fillet::FilletDefinition},
    history::DocumentSnapshot,
};

struct BlendInput<'a> {
    body_source: FeatureId,
    body: &'a [u8],
    edges: &'a [Vec<u8>],
    distance: f64,
    kind: PartBlendKind,
}

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_fillet(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &FilletDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let resolved = definition
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::FilletInput)?;
        if definition.options().is_default() {
            return self.evaluate_blend(
                backend,
                feature,
                BlendInput {
                    body_source: definition.body_source(),
                    body: definition.body(),
                    edges: definition.edges(),
                    distance: resolved.radius,
                    kind: PartBlendKind::Fillet,
                },
            );
        }
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "",
            |backend, before| {
                backend.evaluate_fillet_v2(feature, before, definition.edges(), resolved)
            },
        )
    }
    pub(super) fn evaluate_chamfer(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &ChamferDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let resolved = definition
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::ChamferInput)?;
        if definition.options().is_default() {
            return self.evaluate_blend(
                backend,
                feature,
                BlendInput {
                    body_source: definition.body_source(),
                    body: definition.body(),
                    edges: definition.edges(),
                    distance: resolved.distance,
                    kind: PartBlendKind::Chamfer,
                },
            );
        }
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "",
            |backend, before| {
                backend.evaluate_chamfer_v2(feature, before, definition.edges(), resolved)
            },
        )
    }
    fn evaluate_blend(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        input: BlendInput<'_>,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slot = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            input.body_source,
            input.body,
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        let before = self.bodies.get(&slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "body slot {slot:?}: expected a current body"
            ))
        })?;
        let result =
            backend.evaluate_blend(input.kind, feature, before, input.edges, input.distance)?;
        backend
            .verify_body_reference(&result, input.body)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.commit_replaced_body(slot, feature, result)
    }
}
