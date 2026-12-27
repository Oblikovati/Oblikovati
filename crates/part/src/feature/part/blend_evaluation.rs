// SPDX-License-Identifier: GPL-2.0-only
//! Validate isolated blend replacements before changing the current body set.
use super::{
    PartBlendKind, PartFeatureEvaluation, PartFeatureFailure, body_resolution::resolve_body_slot,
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
        def: &FilletDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let resolved = def
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::FilletInput)?;
        if def.options().is_default() {
            let input = BlendInput {
                body_source: def.body_source(),
                body: def.body(),
                edges: def.edges(),
                distance: resolved.radius,
                kind: PartBlendKind::Fillet,
            };
            return self.evaluate_blend(backend, feature, input);
        }
        self.replace_resolved_body(
            backend,
            feature,
            def.body_source(),
            def.body(),
            "",
            |b, cur| b.evaluate_fillet_v2(feature, cur, def.edges(), resolved),
        )
    }
    pub(super) fn evaluate_chamfer(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        def: &ChamferDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let resolved = def
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::ChamferInput)?;
        if def.options().is_default() {
            let input = BlendInput {
                body_source: def.body_source(),
                body: def.body(),
                edges: def.edges(),
                distance: resolved.distance,
                kind: PartBlendKind::Chamfer,
            };
            return self.evaluate_blend(backend, feature, input);
        }
        self.replace_resolved_body(
            backend,
            feature,
            def.body_source(),
            def.body(),
            "",
            |b, cur| b.evaluate_chamfer_v2(feature, cur, def.edges(), resolved),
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
