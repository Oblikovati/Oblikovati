// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Modify Thicken/Offset features during ordered part replay (#3918).
use super::super::blend::extrusion_boolean::BooleanFailure;
use super::*;
use crate::feature::thicken_offset::{ResolvedThickenOffset, ThickenBoolean, ThickenOutputMode};

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_thicken_offset(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedThickenOffset,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let result = body
            .evaluate_thicken_offset_result(self.history, self.document, feature, &input)
            .map_err(|d| thicken_decline_failure(feature, d))?;
        let replaces = input.output == ThickenOutputMode::Solid
            && (input.automatic_blending || input.boolean != ThickenBoolean::NewSolid);
        if replaces {
            return self.verify_and_return(body, result);
        }
        Ok(result)
    }
}

fn thicken_decline_failure(
    feature: FeatureId,
    decline: BooleanFailure,
) -> PartFeatureFailure<EvaluationFailure> {
    let (kind, msg) = match decline {
        BooleanFailure::UnchangedCut { faces, .. } => (
            Kind::UnchangedCut,
            format!("The Thicken operation did not change the target body ({faces} faces)."),
        ),
        BooleanFailure::Refused(m) => (Kind::InvalidResult, m),
    };
    PartFeatureFailure::Kernel(
        Phase::Prism
            .refused(kind, Entity::Body, msg)
            .for_feature(feature),
    )
}
