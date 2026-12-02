// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Direct Edit features during ordered part replay (#3918).
use super::eval_helpers::kernel_refusal;
use super::*;
use oblikovati_model::feature::direct_edit::ResolvedDirectEdit;

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_direct_edit(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedDirectEdit,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let candidate = body
            .direct_edit_candidate(self.history, self.document, &input)
            .map_err(|message| kernel_refusal(Phase::MoveBody, feature, message))?;
        self.finalize_candidate_with_ref_error(feature, body, candidate)
    }
}
