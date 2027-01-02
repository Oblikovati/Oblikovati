// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Surface Fit Mesh Face features during ordered part replay (#3918).
use super::{
    PartFeatureEvaluation, PartFeatureFailure,
    body_resolution::{resolve_body_face, resolve_body_frame_origin},
};
use crate::{
    document_sketch::SketchFrameTopologyOrigin,
    feature::{
        FeatureId, fit_mesh_face::FitMeshFaceDefinition, work_plane::WorkPlaneFaceReference,
    },
    history::DocumentSnapshot,
};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_fit_mesh_face(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &FitMeshFaceDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slot =
            self.resolve_slot(backend, definition.body_source(), definition.target_body())?;
        let target = self.require_body(slot, "fit mesh face target slot")?;
        let result = backend.evaluate_fit_mesh_face(feature, target, definition.resolve())?;
        // Fit Mesh Face creates a new surface body while leaving the source mesh body intact.
        self.bodies.insert(feature.into(), result);
        Ok(())
    }

    pub(super) fn evaluate_datum_entry(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        id: FeatureId,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let (bodies, lineage) = (&self.bodies, &self.body_lineage);
        let face = |r: &WorkPlaneFaceReference| resolve_body_face(bodies, lineage, backend, r);
        let topo =
            |r: &SketchFrameTopologyOrigin| resolve_body_frame_origin(bodies, lineage, backend, r);
        self.datums
            .evaluate_entry_with_topology(
                &snapshot.work_geometry,
                id,
                &snapshot.parameters,
                &face,
                &topo,
            )
            .map_err(|cause| PartFeatureFailure::Datum(Box::new(cause)))
    }
}
