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
        let (inv_ref, inv_res) = (
            EvaluationFailureKind::InvalidReference,
            EvaluationFailureKind::InvalidResult,
        );
        let (primary_body, deleted, source_shape) = self.bend_part_inputs(feature, body)?;
        let bent_shape = geom::build_bent_solid(&source_shape, &input)
            .map_err(|msg| bend_err(feature, inv_res, msg))?;
        let topology = self
            .wrap_bent_topology(feature, primary_body, deleted, bent_shape)
            .map_err(|msg| bend_err(feature, inv_ref, msg))?
            .inherit_splits_from(body);
        self.verify_and_return(body, NamedSolid::Derived(Box::new(topology)))
    }

    fn bend_part_inputs(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
    ) -> Result<
        (Vec<u8>, Vec<Vec<u8>>, martensite_tkbrep::topods::Shape),
        PartFeatureFailure<EvaluationFailure>,
    > {
        let inv_ref = EvaluationFailureKind::InvalidReference;
        let primary_body = body
            .body_reference_key(self.history, self.document)
            .map_err(|msg| bend_err(feature, inv_ref, msg))?
            .to_vec();
        let deleted = body
            .prior_non_body_keys(self.history, self.document, &primary_body)
            .map_err(|msg| bend_err(feature, inv_ref, msg))?;
        let source_shape = body
            .native_shape(self.history, self.document)
            .map_err(|msg| bend_err(feature, inv_ref, msg))?;
        Ok((primary_body, deleted, source_shape.clone()))
    }

    fn wrap_bent_topology(
        &mut self,
        feature: FeatureId,
        primary_body: Vec<u8>,
        deleted: Vec<Vec<u8>>,
        shape: martensite_tkbrep::topods::Shape,
    ) -> Result<BlendNamedTopology, String> {
        BlendNamedTopology::from_tagged_preserving_body(
            "bend-part",
            PreservedDerivedBody {
                history: self.history,
                document: self.document,
                feature,
                primary_body,
                deleted,
                shape,
                resolution: None,
            },
        )
    }
}

fn bend_err(
    feature: FeatureId,
    kind: EvaluationFailureKind,
    msg: String,
) -> PartFeatureFailure<EvaluationFailure> {
    crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(feature, kind, msg)
}

#[cfg(test)]
#[path = "bend_part_tests.rs"]
mod tests;
