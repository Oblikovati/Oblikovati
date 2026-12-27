// SPDX-License-Identifier: GPL-2.0-only
//! Construct a named Delete Face result during ordered part replay (#3918).
use super::*;
use crate::feature::delete_face::ResolvedDeleteFace;

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_delete_face(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedDeleteFace,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let req = blend::DeleteFaceRequest {
            faces: &input.faces,
            heal_remaining_faces: input.heal_remaining_faces,
            select_lump_or_void: input.select_lump_or_void,
        };
        let cand = delete_face_candidate(body, self.history, self.document, &req)
            .map_err(|m| delete_face_failure(feature, m))?;
        let named = cand
            .name_topology(self.history, self.document, feature)
            .map_err(|m| delete_face_failure(feature, m))?;
        self.verify_and_return(body, NamedSolid::Derived(Box::new(named)))
    }
}

fn delete_face_candidate(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    request: &blend::DeleteFaceRequest<'_>,
) -> Result<BlendCandidate, String> {
    match body {
        NamedSolid::Prism(b) => b.delete_face_candidate(history, document, request),
        NamedSolid::Derived(b) => b.delete_face_candidate(history, document, request),
    }
}

fn delete_face_failure(
    feature: FeatureId,
    message: String,
) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Shell
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}
