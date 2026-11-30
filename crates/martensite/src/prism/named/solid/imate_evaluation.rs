// SPDX-License-Identifier: GPL-2.0-only
//! Non-destructive Part Author iMate B-rep face verification and lineage preservation (#3918).
use super::*;
use oblikovati_model::feature::imate::ResolvedIMate;

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_imate(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedIMate,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if input.entity.is_empty() {
            return Err(imate_failure(
                feature,
                "iMate entity: expected a selected geometry reference".into(),
            ));
        }
        // Verify that the authored iMate entity resolves to a real B-rep face on the current solid.
        body.native_face(self.history, self.document, &input.entity)
            .map_err(|cause| imate_failure(feature, format!("missing iMate face: {cause}")))?;
        let candidate = body
            .rigid_candidate(
                self.history,
                self.document,
                &[RigidMotion::Translation([0.0, 0.0, 0.0])],
            )
            .map_err(|message| imate_failure(feature, message))?;
        let mut named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(|message| imate_failure(feature, message))?;
        if let Some(colors) = body.finish_face_colors() {
            named.set_finish_face_colors(colors.clone());
        }
        if !body.thread_overlay_triangles().is_empty() {
            named.set_thread_overlays(body.thread_overlay_triangles().to_vec());
        }
        let result = NamedSolid::Derived(Box::new(named));
        self.verify_result_lineage(body, &result)
            .map_err(PartFeatureFailure::BodyReference)?;
        Ok(result)
    }
}

fn imate_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Hole
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}
