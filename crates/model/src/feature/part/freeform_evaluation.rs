// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Freeform features during ordered part replay (#3918).
use super::{
    PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure,
    body_lineage::{BodyLineageIndex, BodySlot},
    body_resolution::resolve_body_face,
};
use crate::{
    feature::{
        FeatureId,
        freeform::FreeformDefinition,
        work_axis::WorkAxisReferenceExt,
        work_plane::{WorkPlaneReference, WorkPlaneResolver},
    },
    sketch::SketchPlane,
};

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_freeform<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        backend: &mut B,
        feature: FeatureId,
        definition: &FreeformDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        // An unfinished Form is actively being sculpted in the Freeform environment
        // and only publishes a solid B-rep body upon Finish Freeform.
        if !definition.is_finished() {
            return Ok(());
        }
        let bodies = &self.bodies;
        let lineage = &self.body_lineage;
        let datums = &self.datums;
        let resolved = definition
            .resolve(
                |reference| resolve_freeform_plane(datums, bodies, lineage, backend, reference),
                |axis_ref| {
                    axis_ref
                        .line(datums)
                        .map(|line| line.direction())
                        .map_err(|cause| cause.to_string())
                },
            )
            .map_err(PartFeatureFailure::BodyReference)?;
        let result = backend.evaluate_freeform(feature, resolved)?;
        self.body_lineage
            .register(feature)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.insert(feature.into(), result);
        Ok(())
    }
}

fn resolve_freeform_plane<
    Body,
    Failure,
    B: PartFeatureEvaluator<Body = Body, Failure = Failure>,
>(
    datums: &crate::feature::work_plane::WorkPlaneEvaluation,
    bodies: &std::collections::BTreeMap<BodySlot, Body>,
    lineage: &BodyLineageIndex,
    backend: &B,
    reference: &WorkPlaneReference,
) -> Result<SketchPlane, String> {
    match reference {
        WorkPlaneReference::Origin(origin) => Ok(origin.plane()),
        WorkPlaneReference::Feature(id) => datums.plane(*id).map_err(|cause| cause.to_string()),
        WorkPlaneReference::Face(face) | WorkPlaneReference::GoPrismFace(face) => {
            resolve_body_face(bodies, lineage, backend, face).map_err(|cause| cause.to_string())
        }
    }
}
