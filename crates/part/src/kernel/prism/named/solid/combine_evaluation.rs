// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Modify Combine solid Booleans during ordered part replay (#3918).
use super::super::blend::extrusion_boolean::BooleanFailure;
use super::*;
use crate::feature::combine::ResolvedCombine;

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_combine(
        &mut self,
        feature: FeatureId,
        base: &NamedSolid,
        tools: &[&NamedSolid],
        input: ResolvedCombine,
    ) -> Result<Vec<NamedSolid>, PartFeatureFailure<EvaluationFailure>> {
        let kept_by = input.keep_toolbodies.then_some(feature);
        let candidate = base
            .combine_candidate(self.history, self.document, tools, kept_by, input.operation)
            .map_err(|d| combine_decline_failure(feature, d))?;
        self.finalize_boolean_candidate(feature, base, candidate, None, |msg| {
            combine_failure(
                feature,
                crate::kernel::EvaluationFailureKind::InvalidResult,
                msg,
            )
        })
    }
}

fn combine_decline_failure(
    feature: FeatureId,
    decline: BooleanFailure,
) -> PartFeatureFailure<EvaluationFailure> {
    use crate::kernel::EvaluationFailureKind::{InvalidResult, UnchangedCut};
    match decline {
        BooleanFailure::UnchangedCut { faces, .. } => combine_failure(
            feature,
            UnchangedCut,
            format!("The Combine operation did not change the target body ({faces} faces)."),
        ),
        BooleanFailure::Refused(msg) => combine_failure(feature, InvalidResult, msg),
    }
}

fn combine_failure(
    feature: FeatureId,
    kind: crate::kernel::EvaluationFailureKind,
    message: String,
) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        crate::kernel::EvaluationPhase::Prism
            .refused(kind, crate::kernel::EvaluationEntity::Body, message)
            .for_feature(feature),
    )
}
