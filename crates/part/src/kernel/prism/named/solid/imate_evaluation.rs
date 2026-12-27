// SPDX-License-Identifier: GPL-2.0-only
//! Non-destructive Part Author iMate B-rep face verification and lineage preservation (#3918).
use super::display_marks::inherit_display;
use super::*;
use crate::feature::imate::ResolvedIMate;

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_imate(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedIMate,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.verify_imate_entity(feature, body, &input.entity)?;
        let cand = body
            .rigid_candidate(
                self.history,
                self.document,
                &[RigidMotion::Translation([0.0; 3])],
            )
            .map_err(|m| imate_failure(feature, m))?;
        let mut named = cand
            .name_topology(self.history, self.document, feature)
            .map_err(|m| imate_failure(feature, m))?;
        inherit_display(&mut named, body);
        self.verify_and_return(body, NamedSolid::Derived(Box::new(named)))
    }

    fn verify_imate_entity(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        entity: &[u8],
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        if entity.is_empty() {
            return Err(imate_failure(
                feature,
                "iMate entity: expected a selected geometry reference".into(),
            ));
        }
        body.native_face(self.history, self.document, entity)
            .map_err(|c| imate_failure(feature, format!("missing iMate face: {c}")))?;
        Ok(())
    }
}

fn imate_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Hole
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}
