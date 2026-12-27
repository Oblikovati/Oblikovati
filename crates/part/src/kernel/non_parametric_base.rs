// SPDX-License-Identifier: GPL-2.0-only
//! Certified Part `NonParametricBaseFeature` replay evaluation (ADR-0044, #4246).

use crate::feature::{
    FeatureId,
    non_parametric_base::{NonParametricBaseOutputType, ResolvedNonParametricBase},
    part::PartFeatureFailure,
};
use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationFailure, EvaluationFailureKind,
    NamedSolid, PrismResolution,
    transient_brep::{build_model_definition_shape, certify_shape},
};
use martensite_tkbrep::topods::Shape;

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate a `NonParametricBaseFeature` into a certified Martensite `NamedSolid`.
    pub(crate) fn evaluate_named_non_parametric_base(
        &mut self,
        feature: FeatureId,
        mut input: ResolvedNonParametricBase,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let err = |msg| base_err(feature, msg);
        if input.output_type == NonParametricBaseOutputType::Surface {
            input.definition.solid = false;
        }
        let (shape, _, has_faces) = build_model_definition_shape(&input.definition).map_err(err)?;
        certify_shape(&shape, "nonParametricBaseFeature").map_err(err)?;
        let res = self.source_body_resolution(&shape).map_err(err)?;
        self.build_base_topology(feature, input.output_type, has_faces, shape, res)
    }

    fn build_base_topology(
        &mut self,
        feature: FeatureId,
        output_type: NonParametricBaseOutputType,
        has_faces: bool,
        shape: Shape,
        res: Option<PrismResolution>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let topo = BlendNamedTopology::from_non_parametric_base(
            self.history,
            self.document,
            feature,
            output_type,
            has_faces,
            shape,
            res,
        )
        .map_err(|msg| base_err(feature, msg))?;
        Ok(NamedSolid::Derived(Box::new(topo)))
    }
}

fn base_err(feature: FeatureId, msg: String) -> PartFeatureFailure<EvaluationFailure> {
    crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(
        feature,
        EvaluationFailureKind::InvalidResult,
        msg,
    )
}
