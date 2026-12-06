// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Surface Boundary Patch features during ordered part replay (#3918).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::{
    feature::{FeatureId, boundary_patch::BoundaryPatchDefinition},
    history::DocumentSnapshot,
};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_boundary_patch(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &BoundaryPatchDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let input = definition
            .resolve_for_replay(snapshot, &self.datums)
            .map_err(PartFeatureFailure::BodyReference)?;
        let result = backend.evaluate_boundary_patch(feature, input)?;
        self.body_lineage
            .register(feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.insert(feature.into(), result);
        Ok(())
    }
}
