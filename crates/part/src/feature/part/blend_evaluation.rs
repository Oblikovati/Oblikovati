// SPDX-License-Identifier: GPL-2.0-only
//! Validate isolated blend replacements before changing the current body set.
use super::{PartBlendKind, PartFeatureEvaluation, PartFeatureFailure};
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

impl<'a> BlendInput<'a> {
    fn from_fillet(def: &'a FilletDefinition, distance: f64) -> Self {
        Self {
            body_source: def.body_source(),
            body: def.body(),
            edges: def.edges(),
            distance,
            kind: PartBlendKind::Fillet,
        }
    }

    fn from_chamfer(def: &'a ChamferDefinition, distance: f64) -> Self {
        Self {
            body_source: def.body_source(),
            body: def.body(),
            edges: def.edges(),
            distance,
            kind: PartBlendKind::Chamfer,
        }
    }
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
            return self.evaluate_blend(
                backend,
                feature,
                BlendInput::from_fillet(def, resolved.radius),
            );
        }
        let (src, body, edges) = (def.body_source(), def.body(), def.edges());
        self.replace_resolved_body(backend, feature, src, body, "", |b, c| {
            b.evaluate_fillet_v2(feature, c, edges, resolved)
        })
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
            return self.evaluate_blend(
                backend,
                feature,
                BlendInput::from_chamfer(def, resolved.distance),
            );
        }
        let (src, body, edges) = (def.body_source(), def.body(), def.edges());
        self.replace_resolved_body(backend, feature, src, body, "", |b, c| {
            b.evaluate_chamfer_v2(feature, c, edges, resolved)
        })
    }

    fn evaluate_blend(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        input: BlendInput<'_>,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slot = self.resolve_slot(backend, input.body_source, input.body)?;
        let before = self.require_body(slot, "body slot")?;
        let res =
            backend.evaluate_blend(input.kind, feature, before, input.edges, input.distance)?;
        self.verify_and_commit_replaced(backend, slot, feature, input.body, res)
    }
}
