// SPDX-License-Identifier: GPL-2.0-only
use super::{
    PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure,
    body_resolution::{resolve_body_face, resolve_body_face_slot, resolve_body_slot},
};
use crate::{
    feature::{
        FeatureId,
        sketch_prism::{
            SketchPrismDefinition, SketchPrismExtent, SketchPrismTarget, SurfaceExtrudeBound,
            SurfaceExtrudeBounds,
        },
        work_geometry::DatumFaceResolver,
        work_plane::{WorkPlaneFaceReference, WorkPlaneReference, WorkPlaneResolver},
    },
    history::DocumentSnapshot,
};

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn try_resolve_surface_bounds<
        'a,
        B: PartFeatureEvaluator<Body = Body, Failure = Failure>,
    >(
        &'a self,
        backend: &B,
        definition: &'a SketchPrismDefinition,
    ) -> Result<Option<SurfaceExtrudeBounds<'a, Body>>, PartFeatureFailure<Failure>> {
        let (from_ref, to_ref) = match definition.extent() {
            Some(SketchPrismExtent::ToFace { to }) => (None, Some(to)),
            Some(SketchPrismExtent::FromTo { from, to }) => (Some(from), Some(to)),
            _ => return Ok(None),
        };
        let has_face = matches!(
            from_ref,
            Some(WorkPlaneReference::Face(_) | WorkPlaneReference::GoPrismFace(_))
        ) || matches!(
            to_ref,
            Some(WorkPlaneReference::Face(_) | WorkPlaneReference::GoPrismFace(_))
        );
        if !has_face {
            return Ok(None);
        }
        let resolve_one = |reference: &'a WorkPlaneReference| -> Result<
            SurfaceExtrudeBound<'a, Body>,
            PartFeatureFailure<Failure>,
        > {
            match reference {
                WorkPlaneReference::Face(face) | WorkPlaneReference::GoPrismFace(face) => {
                    let slot =
                        resolve_body_face_slot(&self.bodies, &self.body_lineage, backend, face)
                            .map_err(PartFeatureFailure::BodyReference)?;
                    let body = self.bodies.get(&slot).ok_or_else(|| {
                        PartFeatureFailure::BodyReference(format!(
                            "surface extent body slot {slot:?}: expected an active body"
                        ))
                    })?;
                    Ok(SurfaceExtrudeBound::Face(body, face.key()))
                }
                WorkPlaneReference::Origin(origin) => {
                    let frame = origin.plane();
                    Ok(SurfaceExtrudeBound::Plane(
                        frame.recipe().origin,
                        frame.normal(),
                    ))
                }
                WorkPlaneReference::Feature(plane_id) => {
                    let frame = self
                        .datums
                        .plane(*plane_id)
                        .map_err(|cause| PartFeatureFailure::BodyReference(cause.to_string()))?;
                    Ok(SurfaceExtrudeBound::Plane(
                        frame.recipe().origin,
                        frame.normal(),
                    ))
                }
            }
        };
        Ok(Some(SurfaceExtrudeBounds {
            from: from_ref.map(resolve_one).transpose()?,
            to: to_ref.map(resolve_one).transpose()?,
            direction: definition.direction(),
        }))
    }

    pub(super) fn replace_with_prism<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        target: &SketchPrismTarget,
        definition: &SketchPrismDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let slot = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            target.source(),
            target.key(),
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        let body = &self.bodies[&slot];
        let resolver = DatumFaceResolver {
            datums: &self.datums,
            resolve_face: &|reference: &WorkPlaneFaceReference| {
                resolve_body_face(&self.bodies, &self.body_lineage, backend, reference)
            },
        };
        let result = match definition.resolve_with_datums(
            snapshot,
            &self.datums,
            &resolver,
            |plane, direction| backend.prism_through_all_span(body, plane, direction),
        ) {
            Ok(input) => {
                backend.evaluate_prism_boolean(feature, body, input, target.operation())?
            }
            Err(planar_err) => {
                if let Some(bounds) = self.try_resolve_surface_bounds(backend, definition)? {
                    let input = definition
                        .resolve_for_surface_extent(snapshot, &self.datums)
                        .map_err(PartFeatureFailure::Inputs)?;
                    backend.evaluate_prism_to_surface(
                        feature,
                        Some((body, target.operation())),
                        input,
                        bounds,
                    )?
                } else {
                    return Err(PartFeatureFailure::Inputs(planar_err));
                }
            }
        };
        self.accept_body_replacement(backend, feature, slot, target.key(), result)
    }

    pub(super) fn accept_body_replacement<
        B: PartFeatureEvaluator<Body = Body, Failure = Failure>,
    >(
        &mut self,
        backend: &B,
        feature: FeatureId,
        slot: super::body_lineage::BodySlot,
        key: &[u8],
        result: Body,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        backend
            .verify_body_reference(&result, key)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.body_lineage
            .replace(slot, feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.remove(&slot);
        self.bodies.insert(feature.into(), result);
        Ok(())
    }
}
