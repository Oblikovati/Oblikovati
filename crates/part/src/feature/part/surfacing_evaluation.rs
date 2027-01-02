// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate first-class `Surfacing` features during ordered part replay (M49 Step 2, #4251, #4261).
use super::{
    PartFeatureEvaluation, PartFeatureFailure,
    body_lineage::BodySlot,
    body_outputs::{BodyOutput, ReplacedPart},
};
use crate::{
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            LiveInputs, OutputRole, ResolvedSurfacingFeature, SurfacingFeatureDefinition,
            SurfacingGeometryRef, SurfacingOperation, current_body, edge_identity, edge_nurbs,
            face_identity, face_nurbs,
        },
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};
use std::borrow::Cow;

type SurfacingFailure = PartFeatureFailure<EvaluationFailure>;
/// The part before a feature, and the feature.
type SurfacingEdit<'a> = (
    &'a DocumentSnapshot,
    FeatureId,
    &'a SurfacingFeatureDefinition,
);

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn evaluate_surfacing_feature(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SurfacingFeatureDefinition,
    ) -> Result<(), SurfacingFailure> {
        if let Some(projection) = definition.curve_projection() {
            let made = (feature, definition);
            return self.evaluate_projected_curves(snapshot, backend, made, projection);
        }
        let edit = (snapshot, feature, definition);
        if let Err(cause) = definition.require_present_forms(snapshot, feature) {
            return self.fail_without_source(backend, edit, cause);
        }
        self.evaluate_resolved(backend, edit)
    }

    fn evaluate_resolved(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        edit: SurfacingEdit<'_>,
    ) -> Result<(), SurfacingFailure> {
        let (snapshot, feature, definition) = edit;
        let sources = self.with_live_inputs(snapshot, backend, feature, definition);
        if let Err(cause) = definition.require_named_faces(&sources, feature) {
            return self.fail_without_source(backend, edit, cause);
        }
        match definition.resolve_full_with_snapshot(sources.as_ref(), Some(feature)) {
            Ok(resolved) => self.evaluate_bodies(backend, edit, resolved),
            Err(cause) if definition.needs_current_sources() => {
                self.fail_without_source(backend, edit, cause)
            }
            Err(_) => self.evaluate_one_body(backend, edit, definition.resolve()),
        }
    }

    fn evaluate_bodies(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        edit: SurfacingEdit<'_>,
        resolved: ResolvedSurfacingFeature,
    ) -> Result<(), SurfacingFailure> {
        match resolved.sides.is_empty() {
            true => self.evaluate_one_body(backend, edit, resolved),
            false => self.evaluate_several_bodies(backend, edit, resolved),
        }
    }

    fn fail_without_source(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        (_, feature, definition): SurfacingEdit<'_>,
        cause: String,
    ) -> Result<(), SurfacingFailure> {
        // The replaced sources stay in the part, thus the accepted shape would be one more body.
        if definition.side_roles().is_empty() && definition.replacements().next().is_none() {
            self.keep_accepted_shape(backend, feature, definition)?;
        }
        Err(PartFeatureFailure::BodyReference(cause))
    }

    fn evaluate_one_body(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        edit: SurfacingEdit<'_>,
        resolved: ResolvedSurfacingFeature,
    ) -> Result<(), SurfacingFailure> {
        let (_, feature, definition) = edit;
        if definition.joins_sources() {
            return self.evaluate_joined_body(backend, edit, resolved);
        }
        let target = self.resolve_in_place_surfacing_target(backend, edit)?;
        let made = backend.evaluate_surfacing_feature(feature, resolved);
        if made.is_err() && target.is_none() {
            self.keep_accepted_shape(backend, feature, definition)?;
        }
        let made = BodyOutput::new(0, target, made?);
        self.commit_surface_outputs(backend, feature, vec![made])
    }

    /// One body takes the place of several. A source that is not there is a failure, because the other
    /// source would then become one body with a shape that is not in the part.
    fn evaluate_joined_body(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        edit: SurfacingEdit<'_>,
        resolved: ResolvedSurfacingFeature,
    ) -> Result<(), SurfacingFailure> {
        let (_, feature, definition) = edit;
        let part = |(_, source)| {
            self.replaced_part(backend, edit, source)?.ok_or_else(|| {
                PartFeatureFailure::BodyReference(format!(
                    "the joined body replaces {source:?}: expected one live body of a surface tool"
                ))
            })
        };
        let parts = definition.replacements().map(part);
        let parts = parts.collect::<Result<Vec<_>, SurfacingFailure>>()?;
        let body = backend.evaluate_surfacing_feature(feature, resolved)?;
        self.commit_surface_outputs(backend, feature, vec![BodyOutput::new(0, parts, body)])
    }

    /// Make all bodies of the feature before the part changes: when one of them fails, the sources
    /// stay as they are.
    fn evaluate_several_bodies(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        edit: SurfacingEdit<'_>,
        mut resolved: ResolvedSurfacingFeature,
    ) -> Result<(), SurfacingFailure> {
        let first = self.resolve_in_place_surfacing_target(backend, edit)?;
        let mut inputs = Vec::new();
        for (role, input) in resolved.take_sides() {
            let target = self.side_target(backend, edit, role)?;
            inputs.push((role.output(), target, input));
        }
        inputs.insert(0, (0, first, resolved));
        let make = |(output, replaces, input)| {
            let body = backend.evaluate_surfacing_feature(edit.1, input)?;
            Ok(BodyOutput::new(output, replaces, body))
        };
        let outputs: Result<_, SurfacingFailure> = inputs.into_iter().map(make).collect();
        self.commit_surface_outputs(backend, edit.1, outputs?)
    }

    /// The body whose place an additional output takes. When the feature keeps its source, the
    /// output is a new body.
    fn side_target(
        &self,
        backend: &PartKernelEvaluator<'_>,
        edit: SurfacingEdit<'_>,
        role: OutputRole,
    ) -> Result<Option<ReplacedPart>, SurfacingFailure> {
        let source = edit.2.replaced_by(role);
        if source.is_none() && (role.is_new_body() || edit.2.detach().is_some()) {
            return Ok(None);
        }
        let part = source.map(|source| self.replaced_part(backend, edit, source));
        part.transpose()?.flatten().map(Some).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "{role:?} replaces {source:?}: expected one live body of a surface tool"
            ))
        })
    }

    /// A feature that fails with its moved inputs keeps the shape that the user accepted; its
    /// failure stays in the health. The definition holds the inputs of that shape, so the result
    /// does not depend on earlier replays.
    fn keep_accepted_shape(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SurfacingFeatureDefinition,
    ) -> Result<(), SurfacingFailure> {
        match backend.evaluate_surfacing_feature(feature, definition.resolve()) {
            Ok(accepted) => self.register_single_body(feature, accepted),
            Err(_) => Ok(()),
        }
    }

    /// The inputs that an evaluation read, with the edges and the faces that `reader` selects on the
    /// current bodies.
    ///
    /// # Example
    /// ```ignore
    /// let inputs = evaluation.live_inputs_for((scope, document), None, [&reference]);
    /// ```
    pub(crate) fn live_inputs_for<'a>(
        &self,
        place: (&DocumentEditHistory, DocumentGuid),
        reader: Option<FeatureId>,
        references: impl IntoIterator<Item = &'a SurfacingGeometryRef>,
    ) -> LiveInputs {
        let mut inputs = self.live_inputs.clone();
        for reference in references {
            self.read_edge(&mut inputs, place, reader, reference);
            self.read_face(&mut inputs, place, reader, reference);
        }
        inputs
    }

    fn read_edge(
        &self,
        inputs: &mut LiveInputs,
        place: (&DocumentEditHistory, DocumentGuid),
        reader: Option<FeatureId>,
        reference: &SurfacingGeometryRef,
    ) {
        let Some((feature, key)) = edge_identity(reference) else {
            return;
        };
        if let Some(curve) = self.find_in(feature, |body| edge_nurbs(body, place, &key)) {
            inputs.set_edge(reader, (feature, key), curve);
        }
    }

    fn read_face(
        &self,
        inputs: &mut LiveInputs,
        place: (&DocumentEditHistory, DocumentGuid),
        reader: Option<FeatureId>,
        reference: &SurfacingGeometryRef,
    ) {
        let Some((feature, key)) = face_identity(reference) else {
            return;
        };
        if let Some(face) = self.find_in(feature, |body| face_nurbs(body, place, &key)) {
            inputs.set_face(reader, (feature, key), face);
        }
    }

    /// The first result of `read` on the live bodies of `feature`.
    fn find_in<Found>(
        &self,
        feature: FeatureId,
        read: impl FnMut(&NamedSolid) -> Option<Found>,
    ) -> Option<Found> {
        let slots = self.body_lineage.candidates(feature);
        slots
            .filter_map(|slot| self.bodies.get(&slot))
            .find_map(read)
    }

    /// The name of a face has its number in the body, and a reader of the definition needs the
    /// number in the definition (#4405).
    pub(super) fn keep_face_order(&mut self, feature: FeatureId, body: &NamedSolid) {
        if let Some(order) = body.face_order() {
            self.live_inputs.set_face_order(feature, order.clone());
        }
    }

    pub(super) fn with_live_inputs<'a>(
        &mut self,
        snapshot: &'a DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SurfacingFeatureDefinition,
    ) -> Cow<'a, DocumentSnapshot> {
        let place = (backend.history, backend.document);
        self.live_inputs = self.live_inputs_for(place, Some(feature), definition.references());
        if let Some(axis) = definition.followed_axis() {
            self.live_inputs.set_axis(axis, self.datums.axis(axis).ok());
        }
        if self.live_inputs.is_empty() {
            return Cow::Borrowed(snapshot);
        }
        let mut sources = snapshot.clone();
        sources.live_inputs = self.live_inputs.clone();
        Cow::Owned(sources)
    }

    fn resolve_in_place_surfacing_target(
        &self,
        backend: &PartKernelEvaluator<'_>,
        edit: SurfacingEdit<'_>,
    ) -> Result<Option<ReplacedPart>, SurfacingFailure> {
        let source = edit.2.replaced_source();
        let part = source.map(|source| self.replaced_part(backend, edit, source));
        Ok(part.transpose()?.flatten())
    }

    /// The live body of `source`, and the faces of its surface when the body has other surfaces.
    /// A surface that is not in that body is a failure, because the edit would then add a second
    /// surface or remove a different one.
    fn replaced_part(
        &self,
        backend: &PartKernelEvaluator<'_>,
        edit: SurfacingEdit<'_>,
        source: &SurfacingGeometryRef,
    ) -> Result<Option<ReplacedPart>, SurfacingFailure> {
        let Some(slot) = self.replaced_slot(backend, edit, source) else {
            return Ok(None);
        };
        // A scale changes each surface of its object.
        let is_scale = matches!(edit.2.operation(), SurfacingOperation::ScaledObject { .. });
        let made_by = edit.0.work_geometry.get(slot.feature);
        if is_scale || made_by.is_ok_and(|made_by| is_one_form(made_by.definition())) {
            return Ok(Some(slot.into()));
        }
        let place = (backend.history, backend.document);
        let faces = source.surface_faces(&self.bodies[&slot], place, slot.feature);
        let faces = faces.map_err(PartFeatureFailure::BodyReference)?;
        Ok(Some(ReplacedPart { slot, faces }))
    }

    /// The live body of `source` after the edits before this one. When its feature has several
    /// bodies, the key selects one, or else the output that the edits lead to.
    fn replaced_slot(
        &self,
        backend: &PartKernelEvaluator<'_>,
        (snapshot, feature, definition): SurfacingEdit<'_>,
        source: &SurfacingGeometryRef,
    ) -> Option<BodySlot> {
        let target_id = source_feature_id(snapshot, feature, source)?;
        let target = snapshot.work_geometry.get(target_id).ok()?;
        if !definition.can_replace(target.definition()) {
            return None;
        }
        let current = current_body(snapshot, source, target_id, feature);
        self.live_slot((backend.history, backend.document), source, current)
    }

    /// The body of `source` among the live bodies that the output `role` of `feature` became.
    pub(super) fn live_slot(
        &self,
        place: (&DocumentEditHistory, DocumentGuid),
        source: &SurfacingGeometryRef,
        (feature, role): (FeatureId, Option<OutputRole>),
    ) -> Option<BodySlot> {
        let slots = self.body_lineage.candidates(feature);
        let mut live = slots.filter(|slot| self.bodies.contains_key(slot));
        if OutputRole::of_reference(source).is_none() && live.clone().count() == 1 {
            return live.next();
        }
        let named = live
            .clone()
            .find(|slot| source.names_body(&self.bodies[slot], place));
        let output = role.map_or(0, OutputRole::output);
        named.or_else(|| live.find(|slot| *slot == BodySlot { feature, output }))
    }
}

/// A subdivision form, a mesh, or a curve: an edit always changes the complete body.
pub(super) fn is_one_form(definition: &PartFeatureDefinition) -> bool {
    let PartFeatureDefinition::Surfacing(made) = definition else {
        return matches!(definition, PartFeatureDefinition::Freeform(_));
    };
    matches!(
        made.operation(),
        SurfacingOperation::SubdSurface { .. }
            | SurfacingOperation::MeshSurface { .. }
            | SurfacingOperation::Curve3D { .. }
            | SurfacingOperation::SymmetryAlignCurve { .. }
            | SurfacingOperation::ProjectedCurves { .. }
            | SurfacingOperation::CurvePieces { .. }
    )
}

fn source_feature_id(
    snapshot: &DocumentSnapshot,
    feature: FeatureId,
    source: &SurfacingGeometryRef,
) -> Option<FeatureId> {
    if let Some(id) = source.bound_feature_id() {
        return (id != feature).then_some(id);
    }
    let name = source.body_feature_name()?;
    let features = snapshot.work_geometry.features().iter();
    let mut named = features.filter(|record| record.id() != feature && record.name() == name);
    named.next().map(|record| record.id())
}
