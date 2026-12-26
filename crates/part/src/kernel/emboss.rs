// SPDX-License-Identifier: GPL-2.0-only
//! Certified Emboss evaluation on top of the named sketch-prism Boolean pipeline.
use crate::feature::{
    FeatureId,
    part::PartFeatureFailure,
    sketch_emboss::{EmbossType, ResolvedSketchEmboss},
    sketch_prism::{PrismBoolean, ThroughAllDirection},
};
use crate::kernel::{
    CertifiedNamedSolidEvaluator, EvaluationEntity, EvaluationFailure, EvaluationFailureKind,
    EvaluationPhase, NamedSolid,
};
use crate::{
    sketch::SketchPlane,
    tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL},
    vec3::{cross, dot, norm, sub},
};

const PLANE_INTERIOR_EPS: f64 = 1e-6;
/// A plane on a face of the solid has no material on one side, thus the span has no end there.
const NOT_INSIDE: &str = "Edit Emboss Feature Failed: Emboss/Engrave from Plane requires the sketch plane to intersect the solid interior";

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
            let face = self.resolve_planar_face(body, face_key);
            face.and_then(|face| require_on_sketch(&face, &input.sketch.plane))
                .map_err(|cause| failure(format!("emboss wrap face: {cause}")))?;
        }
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
                    input.prism(signed),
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
                    input.prism(signed),
                    PrismBoolean::Cut,
                )?;
                single_emboss_solid(feature, solids)
            }
            EmbossType::EmbossEngraveFromPlane => {
                let (min_t, max_t) = self
                    .prism_through_all_span(body, input.sketch.plane, ThroughAllDirection::Positive)
                    .map_err(|cause| failure(format!("{NOT_INSIDE}: {cause}")))?;
                if min_t >= -PLANE_INTERIOR_EPS || max_t <= PLANE_INTERIOR_EPS {
                    return Err(failure(NOT_INSIDE.into()));
                }
                let raised = single_emboss_solid(
                    feature,
                    self.evaluate_named_prism_boolean(
                        feature,
                        body,
                        input.prism(input.depth),
                        PrismBoolean::Join,
                    )?,
                )?;
                let solids = self.evaluate_named_prism_boolean(
                    feature,
                    &raised,
                    input.prism(-input.depth),
                    PrismBoolean::Cut,
                )?;
                single_emboss_solid(feature, solids)
            }
        }
    }
}

/// On its own plane a profile follows the face without a bend. The kernel cannot move or bend a
/// profile, thus the result would be wrong for each other face.
fn require_on_sketch(face: &SketchPlane, sketch: &SketchPlane) -> Result<(), String> {
    let normal = face.normal();
    let turn = norm(cross(normal, sketch.normal()));
    let height = dot(sub(sketch.recipe().origin, face.recipe().origin), normal);
    if turn < DIRECTION_TOL && height.abs() < GEOMETRIC_COINCIDENCE_TOL {
        return Ok(());
    }
    Err(format!(
        "face {height} cm from the sketch, with a turn of {turn}: expected a face on the plane of the sketch"
    ))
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
