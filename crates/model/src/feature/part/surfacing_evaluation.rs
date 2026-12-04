// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate first-class `Surfacing` features during ordered part replay (M49 Step 2, #4251, #4261).
use super::{PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure};
use crate::feature::{FeatureId, surfacing_feature::SurfacingFeatureDefinition};

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_surfacing_feature<
        B: PartFeatureEvaluator<Body = Body, Failure = Failure>,
    >(
        &mut self,
        backend: &mut B,
        feature: FeatureId,
        definition: &SurfacingFeatureDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let resolved = definition.resolve();
        let result = backend.evaluate_surfacing_feature(feature, resolved)?;
        self.body_lineage
            .register(feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.insert(feature.into(), result);
        Ok(())
    }
}
