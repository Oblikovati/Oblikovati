// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate `NonParametricBaseFeature` during ordered part replay (ADR-0044, #4246).
use super::{PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure};
use crate::feature::{FeatureId, non_parametric_base::NonParametricBaseDefinition};

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_non_parametric_base<
        B: PartFeatureEvaluator<Body = Body, Failure = Failure>,
    >(
        &mut self,
        backend: &mut B,
        feature: FeatureId,
        definition: &NonParametricBaseDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let resolved = definition.resolve();
        let result = backend.evaluate_non_parametric_base(feature, resolved)?;
        self.body_lineage
            .register(feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.insert(feature.into(), result);
        Ok(())
    }
}
