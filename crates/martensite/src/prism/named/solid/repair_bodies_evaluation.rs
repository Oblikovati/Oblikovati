// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Repair Bodies features during ordered part replay (#3918).
use super::*;
use oblikovati_model::feature::repair_bodies::ResolvedRepairBodies;

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_repair_bodies(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedRepairBodies,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let result = body
            .evaluate_repair_bodies_result(self.history, self.document, feature, &input)
            .map_err(|message| {
                PartFeatureFailure::Kernel(
                    crate::EvaluationPhase::Prism
                        .refused(
                            crate::EvaluationFailureKind::InvalidResult,
                            crate::EvaluationEntity::Body,
                            message,
                        )
                        .for_feature(feature),
                )
            })?;
        self.verify_result_lineage(body, &result)
            .map_err(PartFeatureFailure::BodyReference)?;
        Ok(result)
    }
}
