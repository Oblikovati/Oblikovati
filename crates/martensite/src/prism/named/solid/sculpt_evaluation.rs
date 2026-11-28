// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Sculpt features during ordered part replay (#3918).
use super::*;
use oblikovati_model::feature::sculpt::ResolvedSculpt;

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_sculpt(
        &mut self,
        feature: FeatureId,
        target: Option<&NamedSolid>,
        surfaces: &[&NamedSolid],
        input: ResolvedSculpt,
    ) -> Result<Option<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let result = super::super::blend::sculpt::evaluate_sculpt_result(
            target,
            surfaces,
            self.history,
            self.document,
            feature,
            &input,
        )
        .map_err(|message| sculpt_failure(feature, message))?;
        if let (Some(before), Some(after)) = (target, result.as_ref()) {
            self.verify_result_lineage(before, after)
                .map_err(PartFeatureFailure::BodyReference)?;
        }
        Ok(result)
    }
}

fn sculpt_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Prism
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}
