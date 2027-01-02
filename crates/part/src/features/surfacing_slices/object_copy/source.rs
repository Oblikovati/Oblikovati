// SPDX-License-Identifier: GPL-2.0-only
//! The geometry that a copy takes: a surface or a curve of the part.
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{
        FeatureId,
        non_parametric_base::BrepBodyModel,
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation, copy_operation,
            object_body,
        },
    },
    features::{
        add_registry::AddedFeature,
        wire_ext::body_key_and_topo,
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            finalize_with_refs, live_snapshot, single_body_refs, surface_reference_in,
        },
    },
    kernel::NamedSolid,
    surfacing::{object_change::ScaleAxes, object_placement::ObjectPlacement},
};
use oblikovati_api::wire::featureargs::{KIND_CV_CURVE, SurfacingEntityRef};
use oblikovati_foundation::DomainError;

const LABEL: &str = "source of a copy";

/// The body of an object, and the reference to it for an instance.
pub(crate) struct ObjectSource {
    body: BrepBodyModel,
    reference: Option<SurfacingGeometryRef>,
}

impl ObjectSource {
    /// The object of the part that `selector` names.
    pub(in crate::features::surfacing_slices) fn of(
        (doc, part): (&PartDocument, &EvaluatedPart),
        selector: &SurfacingEntityRef,
        label: &str,
    ) -> Result<Self, DomainError> {
        let reference = surface_reference_in((doc, part), selector, label)?;
        refuse_solid(part, reference.bound_feature_id(), label)?;
        let snapshot = live_snapshot(doc, part, std::slice::from_ref(&reference));
        let body = object_body(&snapshot, &reference, doc.first_rolled_back());
        Ok(Self {
            body: body.map_err(|cause| wire_err(label, cause))?,
            reference: Some(reference),
        })
    }

    /// The geometry that the copy `feature` keeps, for an edit of that copy.
    pub(super) fn stored_in(
        doc: &PartDocument,
        feature: FeatureId,
        label: &str,
    ) -> Result<Self, DomainError> {
        let record = doc.features().get(feature);
        let record = record.map_err(|cause| wire_err(label, cause))?;
        let PartFeatureDefinition::Surfacing(copy) = record.definition() else {
            return Err(refuse_stored(label, feature));
        };
        let SurfacingOperation::PlacedCopy { body, .. } = copy.operation() else {
            return Err(refuse_stored(label, feature));
        };
        Ok(Self {
            body: body.as_ref().clone(),
            reference: None,
        })
    }

    pub(crate) fn into_body(self) -> BrepBodyModel {
        self.body
    }

    /// The feature that made the object.
    pub(crate) fn feature(&self) -> Option<FeatureId> {
        self.reference.as_ref().and_then(|it| it.bound_feature_id())
    }

    /// A copy that has no reference to its source.
    pub(crate) fn copy(
        self,
        doc: &PartDocument,
        kind: &str,
        placement: ObjectPlacement,
    ) -> AddedFeature {
        let operation = copy_operation(self.body, placement);
        let operation = operation.map_err(|cause| wire_err(kind, cause))?;
        // The copy of a curve opens in the panel of the CV Curve.
        let tool = match operation {
            SurfacingOperation::Curve3D { .. } => KIND_CV_CURVE,
            _ => kind,
        };
        finalize_with_refs(doc, tool, operation, SurfacingInputRefs::default())
    }

    /// The object in its place, with another size. It replaces its source and follows it.
    pub(crate) fn scaled(
        self,
        doc: &PartDocument,
        kind: &str,
        placement: ObjectPlacement,
        ([rotate, pivot], axes): ([[f64; 3]; 2], Option<ScaleAxes>),
    ) -> AddedFeature {
        let operation = SurfacingOperation::ScaledObject {
            body: Box::new(self.body),
            placement,
            pivot,
            rotate_pivot: (rotate != pivot).then_some(rotate),
            axes,
        };
        finalize_with_refs(doc, kind, operation, single_body_refs(self.reference))
    }

    /// A feature that shows the geometry of its source.
    pub(super) fn instance(
        self,
        doc: &PartDocument,
        kind: &str,
        placement: ObjectPlacement,
    ) -> AddedFeature {
        if self.reference.is_none() {
            return Err(wire_err(kind, "a source in the part, for an instance"));
        }
        let operation = SurfacingOperation::PlacedCopy {
            body: Box::new(self.body),
            placement,
        };
        let references = single_body_refs(self.reference);
        let (_, made) = finalize_with_refs(doc, kind, operation, references)?;
        Ok(("Instance".into(), made))
    }
}

fn is_solid(body: &NamedSolid, part: &EvaluatedPart) -> bool {
    let topology = body_key_and_topo(body, part, LABEL).map(|(_, topology)| topology);
    !body.is_surface() && topology.is_ok_and(|it| it.faces > 0)
}

fn refuse_stored(label: &str, feature: FeatureId) -> DomainError {
    let subject = format!("{label} feature {}", feature.0);
    wire_err(subject, "a copy that keeps its own geometry")
}

/// A sheet of the faces of a solid is not a copy of the solid.
fn refuse_solid(
    part: &EvaluatedPart,
    feature: Option<FeatureId>,
    label: &str,
) -> Result<(), DomainError> {
    let mut bodies = part.evaluation().ordered_body_slots();
    let is_solid = bodies.any(|((id, _), body)| Some(id) == feature && is_solid(body, part));
    match is_solid {
        true => Err(wire_err(
            label,
            "a surface or a curve; use Copy Object for a solid",
        )),
        false => Ok(()),
    }
}
