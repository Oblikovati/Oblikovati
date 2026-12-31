// SPDX-License-Identifier: GPL-2.0-only
//! Project a curve on the current shape of its target during the replay (#4405).
use super::{PartFeatureEvaluation, PartFeatureFailure, surfacing_evaluation::is_one_form};
use crate::{
    feature::{
        FeatureId,
        surfacing_feature::{
            CurveProjection, ResolvedSurfacingFeature, SurfacingFeatureDefinition,
            SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation, current_body,
            resolve_curve_ref_before,
        },
        work_axis::WorkAxisReferenceExt,
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
    kernel::{
        EvaluationFailure, NamedSolid, PartKernelEvaluator, curve_projection::project_on_shape,
    },
};
use martensite_tkbrep::topods::Shape;

type Place<'a> = (&'a DocumentEditHistory, DocumentGuid);
/// A feature that is not in the part yet reads all features that are there.
const NEW_FEATURE: FeatureId = FeatureId(u64::MAX);

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn evaluate_projected_curves(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        (feature, definition): (FeatureId, &SurfacingFeatureDefinition),
        projection: &CurveProjection,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let sources = self.with_live_inputs(snapshot, backend, feature, definition);
        let place = (backend.history, backend.document);
        let inputs = (definition.input_refs(), projection);
        let made = self.projected_curves(place, sources.as_ref(), Some(feature), inputs);
        let operation = made.map_err(PartFeatureFailure::BodyReference)?;
        let input = ResolvedSurfacingFeature::of_operation(operation);
        let body = backend.evaluate_surfacing_feature(feature, input)?;
        self.register_single_body(feature, body)
    }

    /// The projections of the first curve of `refs` on its first surface.
    pub(crate) fn projected_curves(
        &self,
        place: Place<'_>,
        sources: &DocumentSnapshot,
        reader: Option<FeatureId>,
        (refs, projection): (&SurfacingInputRefs, &CurveProjection),
    ) -> Result<SurfacingOperation, String> {
        let inputs = refs.sketch_curve_refs.first().zip(refs.body_refs.first());
        let (source, target) = inputs.ok_or("projection: expected a curve and a surface")?;
        let curve = resolve_curve_ref_before(sources, source, reader)?;
        let target = self.projection_target(place, sources, reader, target)?;
        let rule = projection.rule(|axis| {
            let line = axis.line(&self.datums).map_err(|cause| cause.to_string())?;
            Ok(line.direction())
        })?;
        Ok(SurfacingOperation::ProjectedCurves {
            curves: project_on_shape(&curve, &target, rule)?,
            on_surface: projection.on_surface,
        })
    }

    /// The faces of the selected surface as they are now. A subdivision form is one target.
    fn projection_target(
        &self,
        place: Place<'_>,
        sources: &DocumentSnapshot,
        reader: Option<FeatureId>,
        target: &SurfacingGeometryRef,
    ) -> Result<Shape, String> {
        let missing = || format!("projection on {target:?}: expected a live surface");
        let made_by = target.bound_feature_id().ok_or_else(missing)?;
        let current = current_body(sources, target, made_by, reader.unwrap_or(NEW_FEATURE));
        let slot = self.live_slot(place, target, current).ok_or_else(missing)?;
        let body = &self.bodies[&slot];
        let owner = sources.work_geometry.get(slot.feature);
        if owner.is_ok_and(|owner| is_one_form(owner.definition())) {
            return body.native_shape(place.0, place.1).cloned();
        }
        let faces = target.surface_faces(body, place, slot.feature)?;
        body.faces_or_body(place, &faces)
    }
}
