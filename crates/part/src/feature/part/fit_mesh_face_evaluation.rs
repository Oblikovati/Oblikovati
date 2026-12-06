// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Fit Mesh Face features during ordered part replay (#3918).
use super::{
    PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure,
    body_resolution::{resolve_body_face, resolve_body_frame_origin, resolve_body_slot},
};
use crate::{
    document_sketch::SketchFrameTopologyOrigin,
    feature::{
        FeatureId, fit_mesh_face::FitMeshFaceDefinition, work_plane::WorkPlaneFaceReference,
    },
    history::DocumentSnapshot,
};

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_fit_mesh_face<
        B: PartFeatureEvaluator<Body = Body, Failure = Failure>,
    >(
        &mut self,
        backend: &mut B,
        feature: FeatureId,
        definition: &FitMeshFaceDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let target_slot = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            definition.body_source(),
            definition.target_body(),
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        let target = self.bodies.get(&target_slot).ok_or_else(|| {
            PartFeatureFailure::BodyReference(format!(
                "fit mesh face target slot {target_slot:?}: expected an active mesh body"
            ))
        })?;
        let result = backend.evaluate_fit_mesh_face(feature, target, definition.resolve())?;
        // Fit Mesh Face creates a new surface body while leaving the source mesh body intact.
        self.bodies.insert(feature.into(), result);
        Ok(())
    }

    pub(super) fn evaluate_datum_entry<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &B,
        id: FeatureId,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let bodies = &self.bodies;
        let lineage = &self.body_lineage;
        let resolve_face = |reference: &WorkPlaneFaceReference| {
            resolve_body_face(bodies, lineage, backend, reference)
        };
        let resolve_topology = |reference: &SketchFrameTopologyOrigin| {
            resolve_body_frame_origin(bodies, lineage, backend, reference)
        };
        self.datums
            .evaluate_entry_with_topology(
                &snapshot.work_geometry,
                id,
                &snapshot.parameters,
                &resolve_face,
                &resolve_topology,
            )
            .map_err(|cause| PartFeatureFailure::Datum(Box::new(cause)))
    }
}
