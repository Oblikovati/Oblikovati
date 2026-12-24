// SPDX-License-Identifier: GPL-2.0-only
//! Certified Part `NonParametricBaseFeature` replay evaluation (ADR-0044, #4246).

use crate::feature::{
    FeatureId,
    non_parametric_base::{NonParametricBaseOutputType, ResolvedNonParametricBase},
    part::PartFeatureFailure,
};
use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationFailure, EvaluationFailureKind,
    NamedSolid,
    transient_brep::{build_model_definition_shape, certify_shape},
};

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate a `NonParametricBaseFeature` into a certified Martensite `NamedSolid`.
    pub(crate) fn evaluate_named_non_parametric_base(
        &mut self,
        feature: FeatureId,
        mut input: ResolvedNonParametricBase,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |kind, msg| {
            crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(feature, kind, msg)
        };
        // An explicit surface output wins over a closed solid definition; its faces stay a shell.
        if input.output_type == NonParametricBaseOutputType::Surface {
            input.definition.solid = false;
        }
        let (shape, _face_keys, has_faces) = build_model_definition_shape(&input.definition)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        certify_shape(&shape, "nonParametricBaseFeature")
            .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        let resolution = self
            .source_body_resolution(&shape)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        let topology = BlendNamedTopology::from_non_parametric_base(
            self.history,
            self.document,
            feature,
            input.output_type,
            has_faces,
            shape,
            resolution,
        )
        .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }
}
