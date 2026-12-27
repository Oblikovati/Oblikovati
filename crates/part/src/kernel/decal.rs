// SPDX-License-Identifier: GPL-2.0-only
//! Certified Decal evaluation: verify target face and sketch image, preserving solid lineage.
use crate::feature::{FeatureId, part::PartFeatureFailure, sketch_decal::ResolvedSketchDecal};
use crate::kernel::{
    CertifiedNamedSolidEvaluator, EvaluationEntity, EvaluationFailure, EvaluationFailureKind,
    EvaluationPhase, NamedSolid, RigidMotion,
};

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate a Decal against a live named target solid and face.
    pub(crate) fn evaluate_named_decal(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedSketchDecal<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.validate_decal_target(feature, body, input)?;
        let candidate = body
            .rigid_candidate(
                self.history,
                self.document,
                &[RigidMotion::Translation([0.0, 0.0, 0.0])],
            )
            .map_err(|msg| decal_failure(feature, msg))?;
        let named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.verify_and_return(body, NamedSolid::Derived(Box::new(named)))
    }

    fn validate_decal_target(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedSketchDecal<'_>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let is_planar = self.resolve_planar_face(body, input.target_face).is_ok();
        if !is_planar {
            self.require_live_face(feature, body, input.target_face)?;
        }
        if input.wrap_to_face && is_planar {
            let msg = "decal: Wrap to Face is unavailable for planar faces".into();
            return Err(decal_failure(feature, msg));
        }
        Ok(())
    }

    fn require_live_face(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        target_face: &[u8],
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let keys = body
            .face_reference_keys(self.history, self.document)
            .map_err(|msg| decal_failure(feature, msg))?;
        if keys.iter().any(|key| key.as_slice() == target_face) {
            return Ok(());
        }
        let msg = "decal target face: expected a live named face on the target solid".into();
        Err(decal_failure(feature, msg))
    }
}

fn decal_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        EvaluationPhase::Prism
            .refused(
                EvaluationFailureKind::InvalidResult,
                EvaluationEntity::Body,
                message,
            )
            .for_feature(feature),
    )
}
