// SPDX-License-Identifier: GPL-2.0-only
//! Project a curve on the current shape of its target during the replay (#4405).
use super::{
    PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot,
    surfacing_evaluation::is_one_form,
};
use crate::{
    feature::{
        FeatureId,
        surfacing_feature::{
            CurveParents, CurveProjection, OutputRole, ResolvedSurfacingFeature,
            SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingInputRefs,
            SurfacingOperation, current_body, resolve_curve_ref_before,
        },
        work_axis::WorkAxisReferenceExt,
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
    kernel::{
        EvaluationFailure, NamedSolid, PartKernelEvaluator,
        body_queries::hex_key,
        curve_face_gap::largest_gap,
        curve_projection::{CurveOnFace, project_on_shape},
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
        let mut operation = made.map_err(PartFeatureFailure::BodyReference)?;
        operation.keep_key_type_of(definition.operation());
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
        let (target, faces) = self.projection_target(place, sources, reader, target)?;
        let rule = projection.rule(|axis| {
            let line = axis.line(&self.datums).map_err(|cause| cause.to_string())?;
            Ok(line.direction())
        })?;
        let found = project_on_shape(&curve, &target, rule)?;
        Ok(faces.operation(found, projection.on_surface))
    }

    /// The largest distance in cm between the projections of `feature` and the surface `target`
    /// as it is now, also after a trim of that surface.
    ///
    /// # Example
    /// `let gap = evaluation.projection_gap(place, curve_id, surface)?;`
    pub(crate) fn projection_gap(
        &self,
        (history, document): Place<'_>,
        feature: FeatureId,
        target: &SurfacingGeometryRef,
    ) -> Result<f64, String> {
        let missing = || format!("{target:?}: expected a live surface below the curve");
        let made_by = target.bound_feature_id().ok_or_else(missing)?;
        let role = (made_by, OutputRole::of_reference(target));
        let surface = self.live_slot((history, document), target, role);
        let surface = &self.bodies[&surface.ok_or_else(missing)?];
        let curves = self.bodies.get(&BodySlot::from(feature));
        let curves = curves.ok_or_else(|| format!("{feature:?}: expected live curves"))?;
        largest_gap(
            curves.native_shape(history, document)?,
            surface.native_shape(history, document)?,
        )
    }

    /// The faces of the selected surface as they are now. A subdivision form is one target.
    fn projection_target(
        &self,
        place: Place<'_>,
        sources: &DocumentSnapshot,
        reader: Option<FeatureId>,
        target: &SurfacingGeometryRef,
    ) -> Result<(Shape, NamedFaces), String> {
        let missing = || format!("projection on {target:?}: expected a live surface");
        let made_by = target.bound_feature_id().ok_or_else(missing)?;
        let current = current_body(sources, target, made_by, reader.unwrap_or(NEW_FEATURE));
        let slot = self.live_slot(place, target, current).ok_or_else(missing)?;
        let (body, made_by) = (&self.bodies[&slot], slot.feature);
        if is_made_as_one_form(sources, made_by) {
            let shape = body.native_shape(place.0, place.1)?.clone();
            return Ok((shape, NamedFaces::whole(made_by)));
        }
        let faces = target.surface_faces(body, place, made_by)?;
        let named = NamedFaces::read(body, place, made_by)?;
        Ok((body.faces_or_body(place, &faces)?, named))
    }
}

fn is_made_as_one_form(sources: &DocumentSnapshot, feature: FeatureId) -> bool {
    let owner = sources.work_geometry.get(feature);
    owner.is_ok_and(|owner| is_one_form(owner.definition()))
}

/// The faces of the target with their keys, which give the keys of the projections.
struct NamedFaces {
    made_by: FeatureId,
    faces: Vec<(Vec<u8>, Shape)>,
}

impl NamedFaces {
    /// A subdivision form is one target, and its faces have no meaning for the user.
    fn whole(made_by: FeatureId) -> Self {
        let faces = Vec::new();
        Self { made_by, faces }
    }

    fn read(
        body: &NamedSolid,
        (history, document): Place<'_>,
        made_by: FeatureId,
    ) -> Result<Self, String> {
        let keys = body.face_reference_keys(history, document)?.into_iter();
        let named = keys.map(|key| {
            let face = body.native_face(history, document, &key)?.clone();
            Ok((key, face))
        });
        let faces = named.collect::<Result<_, String>>()?;
        Ok(Self { made_by, faces })
    }

    fn operation(&self, found: Vec<CurveOnFace>, on_surface: bool) -> SurfacingOperation {
        let parts = found.into_iter();
        let (curves, parents) = parts
            .map(|made| (made.curve, self.parents(made.face, made.side)))
            .unzip();
        SurfacingOperation::ProjectedCurves {
            curves,
            on_surface,
            parents,
        }
    }

    /// The face that a projection is on, or the full target when no face is known.
    fn parents(&self, face: Option<Shape>, side: i64) -> CurveParents {
        let is_it = |(_, own): &&(Vec<u8>, Shape)| face.as_ref().is_some_and(|it| own.is_same(it));
        match self.faces.iter().find(is_it) {
            Some((key, _)) => CurveParents::on_face(self.made_by, hex_key(key), side),
            None => CurveParents::on_body(self.made_by, side),
        }
    }
}
