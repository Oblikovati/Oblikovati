// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Repair Bodies features during ordered part replay (#3918).
use super::eval_helpers::prism_refusal;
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
            .map_err(|message| prism_refusal(feature, message))?;
        self.verify_and_return(body, result)
    }
}
