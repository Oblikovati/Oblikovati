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
        if input.wrap_to_face {
            self.validate_emboss_wrap_face(feature, body, &input)?;
        }
        use EmbossType::{EmbossEngraveFromPlane, EmbossFromFace, EngraveFromFace};
        match input.emboss_type {
            EmbossFromFace => {
                self.evaluate_emboss_face_op(feature, body, &input, PrismBoolean::Join)
            }
            EngraveFromFace => {
                self.evaluate_emboss_face_op(feature, body, &input, PrismBoolean::Cut)
            }
            EmbossEngraveFromPlane => self.evaluate_emboss_from_plane(feature, body, &input),
        }
    }

    fn validate_emboss_wrap_face(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        input: &ResolvedSketchEmboss<'_>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        if input.emboss_type == EmbossType::EmbossEngraveFromPlane {
            let msg = "emboss: Wrap to Face is not supported for Emboss/Engrave from Plane".into();
            return Err(emboss_failure(feature, msg));
        }
        let face_key = input.wrap_face.ok_or_else(|| {
            emboss_failure(
                feature,
                "emboss: Wrap to Face requires a selected face".into(),
            )
        })?;
        self.resolve_planar_face(body, face_key)
            .and_then(|face| require_on_sketch(&face, &input.sketch.plane))
            .map_err(|cause| emboss_failure(feature, format!("emboss wrap face: {cause}")))
    }

    fn evaluate_emboss_face_op(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: &ResolvedSketchEmboss<'_>,
        boolean: PrismBoolean,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let sign = match (boolean, input.direction_reversed) {
            (PrismBoolean::Join, false) | (PrismBoolean::Cut, true) => 1.0,
            _ => -1.0,
        };
        let prism = input.prism(sign * input.depth);
        let solids = self.evaluate_named_prism_boolean(feature, body, prism, boolean)?;
        single_emboss_solid(feature, solids)
    }

    fn evaluate_emboss_from_plane(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: &ResolvedSketchEmboss<'_>,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.require_plane_intersects_interior(feature, body, input.sketch.plane)?;
        let raised = self.emboss_boolean(feature, body, input, input.depth, PrismBoolean::Join)?;
        self.emboss_boolean(feature, &raised, input, -input.depth, PrismBoolean::Cut)
    }

    fn require_plane_intersects_interior(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        plane: SketchPlane,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let (min_t, max_t) = self
            .prism_through_all_span(body, plane, ThroughAllDirection::Positive)
            .map_err(|cause| emboss_failure(feature, format!("{NOT_INSIDE}: {cause}")))?;
        if min_t >= -PLANE_INTERIOR_EPS || max_t <= PLANE_INTERIOR_EPS {
            return Err(emboss_failure(feature, NOT_INSIDE.into()));
        }
        Ok(())
    }

    fn emboss_boolean(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: &ResolvedSketchEmboss<'_>,
        depth: f64,
        boolean: PrismBoolean,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let solids =
            self.evaluate_named_prism_boolean(feature, body, input.prism(depth), boolean)?;
        single_emboss_solid(feature, solids)
    }
}

fn emboss_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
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
