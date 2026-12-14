// SPDX-License-Identifier: GPL-2.0-only
//! Certified Emboss evaluation on top of the named sketch-prism Boolean pipeline.
use crate::feature::{
    FeatureId,
    part::PartFeatureFailure,
    sketch_emboss::{EmbossType, ResolvedSketchEmboss},
    sketch_prism::{PrismBoolean, ResolvedSketchPrism, ThroughAllDirection},
};
use crate::kernel::{
    CertifiedNamedSolidEvaluator, EvaluationEntity, EvaluationFailure, EvaluationFailureKind,
    EvaluationPhase, NamedSolid,
};

const PLANE_INTERIOR_EPS: f64 = 1e-6;

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate an Emboss (raise, engrave, or level-to-plane) against a live named target solid.
    pub(crate) fn evaluate_named_emboss(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedSketchEmboss<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |message: String| {
            PartFeatureFailure::Kernel(
                EvaluationPhase::Prism
                    .refused(
                        EvaluationFailureKind::InvalidResult,
                        EvaluationEntity::Body,
                        message,
                    )
                    .for_feature(feature),
            )
        };
        if input.wrap_to_face {
            if input.emboss_type == EmbossType::EmbossEngraveFromPlane {
                return Err(failure(
                    "emboss: Wrap to Face is not supported for Emboss/Engrave from Plane".into(),
                ));
            }
            let Some(face_key) = input.wrap_face else {
                return Err(failure(
                    "emboss: Wrap to Face requires a selected face".into(),
                ));
            };
            self.resolve_planar_face(body, face_key)
                .map_err(|cause| failure(format!("emboss wrap face: {cause}")))?;
        }
        let make_prism = |signed_depth: f64| ResolvedSketchPrism {
            sketch: crate::history::ResolvedDocumentSketch {
                sketch: input.sketch.sketch,
                plane: input.sketch.plane,
                verification: input.sketch.verification,
            },
            sweep_start: input.sketch.plane,
            selection: input.selection,
            additional_outputs: &[],
            displacement: [0., 0., signed_depth],
            taper_radians: input.taper,
            symmetric: false,
            flip_side_to_cut: false,
            thin_feature: None,
        };
        match input.emboss_type {
            EmbossType::EmbossFromFace => {
                let signed = if input.direction_reversed {
                    -input.depth
                } else {
                    input.depth
                };
                let solids = self.evaluate_named_prism_boolean(
                    feature,
                    body,
                    make_prism(signed),
                    PrismBoolean::Join,
                )?;
                single_emboss_solid(feature, solids)
            }
            EmbossType::EngraveFromFace => {
                let signed = if input.direction_reversed {
                    input.depth
                } else {
                    -input.depth
                };
                let solids = self.evaluate_named_prism_boolean(
                    feature,
                    body,
                    make_prism(signed),
                    PrismBoolean::Cut,
                )?;
                single_emboss_solid(feature, solids)
            }
            EmbossType::EmbossEngraveFromPlane => {
                let (min_t, max_t) = self
                    .prism_through_all_span(body, input.sketch.plane, ThroughAllDirection::Positive)
                    .map_err(|cause| failure(format!("emboss from plane: {cause}")))?;
                if min_t >= -PLANE_INTERIOR_EPS || max_t <= PLANE_INTERIOR_EPS {
                    return Err(failure(
                        "Edit Emboss Feature Failed: Emboss/Engrave from Plane requires the sketch plane to intersect the solid interior".into(),
                    ));
                }
                let raised = single_emboss_solid(
                    feature,
                    self.evaluate_named_prism_boolean(
                        feature,
                        body,
                        make_prism(input.depth),
                        PrismBoolean::Join,
                    )?,
                )?;
                let solids = self.evaluate_named_prism_boolean(
                    feature,
                    &raised,
                    make_prism(-input.depth),
                    PrismBoolean::Cut,
                )?;
                single_emboss_solid(feature, solids)
            }
        }
    }
}

fn single_emboss_solid(
    feature: FeatureId,
    solids: Vec<NamedSolid>,
) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
    match <[NamedSolid; 1]>::try_from(solids) {
        Ok([only]) => Ok(only),
        Err(solids) => Err(PartFeatureFailure::Kernel(
            EvaluationPhase::Prism
                .refused(
                    EvaluationFailureKind::InvalidResult,
                    EvaluationEntity::Body,
                    format!(
                        "emboss produced {} solids: expected exactly one",
                        solids.len()
                    ),
                )
                .for_feature(feature),
        )),
    }
}
