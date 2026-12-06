// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate `NonParametricBaseFeature` during ordered part replay (ADR-0044, #4246).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::feature::{FeatureId, non_parametric_base::NonParametricBaseDefinition};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_non_parametric_base(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &NonParametricBaseDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let resolved = definition.resolve();
        let result = backend.evaluate_non_parametric_base(feature, resolved)?;
        self.body_lineage
            .register(feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.insert(feature.into(), result);
        Ok(())
    }
}
