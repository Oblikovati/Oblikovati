// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Ruled Surface features during ordered part replay (#3918).
use super::super::blend::extrusion_boolean::BooleanFailure;
use super::*;
use crate::feature::ruled_surface::ResolvedRuledSurface;

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_ruled_surface(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedRuledSurface,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        body.evaluate_ruled_surface_result(self.history, self.document, feature, &input)
            .map_err(|d| ruled_surface_failure(feature, d))
    }
}

fn ruled_surface_failure(
    feature: FeatureId,
    decline: BooleanFailure,
) -> PartFeatureFailure<EvaluationFailure> {
    let msg = match decline {
        BooleanFailure::UnchangedCut { faces, .. } => {
            format!("Ruled Surface produced no geometry ({faces} faces).")
        }
        BooleanFailure::Refused(msg) => msg,
    };
    PartFeatureFailure::Kernel(
        Phase::Prism
            .refused(Kind::InvalidResult, Entity::Body, msg)
            .for_feature(feature),
    )
}
