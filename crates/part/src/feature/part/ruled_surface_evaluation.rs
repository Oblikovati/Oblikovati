// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Ruled Surface features (creates a new surface body, #3918).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::feature::{
    FeatureId,
    ruled_surface::{RuledSurfaceDefinition, RuledSurfaceVector},
};

type RuledFailure = PartFeatureFailure<crate::kernel::EvaluationFailure>;
type RuledVector = (Option<[f64; 3]>, Option<Vec<u8>>);

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_ruled_surface(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &RuledSurfaceDefinition,
    ) -> Result<(), RuledFailure> {
        let slot =
            self.resolve_slot(backend, definition.body_source(), definition.target_body())?;
        let target = self.require_body(slot, "ruled surface target slot")?;
        let (dir, edge) = self.resolve_ruled_vector(definition)?;
        let resolved = definition.resolve_with_direction(dir, edge);
        let result = backend.evaluate_ruled_surface(feature, target, resolved)?;
        let sheet = result
            .body_to_definition(backend.history, backend.document, true)
            .map_err(PartFeatureFailure::RuledSurfaceInput)?;
        self.live_inputs.set_sheet(feature, sheet);
        self.register_single_body(feature, result)
    }

    fn resolve_ruled_vector(
        &self,
        definition: &RuledSurfaceDefinition,
    ) -> Result<RuledVector, RuledFailure> {
        match definition.vector() {
            None => Ok((None, None)),
            Some(RuledSurfaceVector::WorkAxis(axis_id)) => {
                let axis = self
                    .datums
                    .axis(*axis_id)
                    .map_err(|cause| PartFeatureFailure::RuledSurfaceInput(cause.to_string()))?;
                Ok((Some(axis.direction()), None))
            }
            Some(RuledSurfaceVector::Edge { edge, .. }) => Ok((None, Some(edge.clone()))),
            Some(fixed) => Ok((fixed.origin_direction(), None)),
        }
    }
}
