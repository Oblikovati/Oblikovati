// SPDX-License-Identifier: GPL-2.0-only
//! Certified Part Modify Bend Part B-rep evaluation (#3918).
#[path = "bend_part_geom.rs"]
mod geom;

use crate::feature::{FeatureId, bend_part::ResolvedBendPart, part::PartFeatureFailure};
use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationFailure, EvaluationFailureKind,
    NamedSolid, PreservedDerivedBody,
};

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate a Bend Part feature by splitting the solid at the bend plane, constructing
    /// an exact revolved cylindrical bend elbow, rotating the moving flange, and fusing.
    pub(crate) fn evaluate_named_bend_part(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedBendPart,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |kind, msg| {
            crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(feature, kind, msg)
        };
        let primary_body = body
            .body_reference_key(self.history, self.document)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidReference, msg))?
            .to_vec();
        let deleted = body
            .prior_non_body_keys(self.history, self.document, &primary_body)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidReference, msg))?;
        let source_shape = body
            .native_shape(self.history, self.document)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidReference, msg))?;
        let bent_shape = geom::build_bent_solid(source_shape, &input)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        let topology = BlendNamedTopology::from_tagged_preserving_body(
            "bend-part",
            PreservedDerivedBody {
                history: self.history,
                document: self.document,
                feature,
                primary_body,
                deleted,
                shape: bent_shape,
                resolution: None,
            },
        )
        .map_err(|msg| failure(EvaluationFailureKind::InvalidReference, msg))?
        .inherit_splits_from(body);
        let result = NamedSolid::Derived(Box::new(topology));
        self.verify_result_lineage(body, &result)
            .map_err(PartFeatureFailure::BodyReference)?;
        Ok(result)
    }
}

#[cfg(test)]
#[path = "bend_part_tests.rs"]
mod tests;
