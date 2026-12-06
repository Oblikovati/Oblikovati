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
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |kind, message| {
            PartFeatureFailure::Kernel(
                crate::kernel::EvaluationPhase::Prism
                    .refused(kind, crate::kernel::EvaluationEntity::Body, message)
                    .for_feature(feature),
            )
        };
        let candidate = base
            .combine_candidate(self.history, self.document, tools, input.operation)
            .map_err(|decline| match decline {
                BooleanFailure::UnchangedCut { faces, .. } => failure(
                    crate::kernel::EvaluationFailureKind::UnchangedCut,
                    format!(
                        "The Combine operation did not change the target body ({faces} faces)."
                    ),
                ),
                BooleanFailure::Refused(message) => {
                    failure(crate::kernel::EvaluationFailureKind::InvalidResult, message)
                }
            })?;
        let named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(|message| {
                failure(crate::kernel::EvaluationFailureKind::InvalidResult, message)
            })?;
        self.verify_and_return(base, NamedSolid::Derived(Box::new(named)))
    }
}
