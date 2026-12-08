// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig bridge for sketch placement over `oblikovati-part`.

use super::DocumentSnapshot;
use crate::{
    document_sketch::{DocumentSketchId, PlacedSketch, SketchAxisResolver, SketchSolveDiagnostics},
    feature::work_plane::WorkPlaneEvaluation,
    sketch::{SketchError, SketchPlane, SketchPoint2D},
};
use oblikovati_part::legacy::eval_source::PartEvalSource;
pub use oblikovati_part::legacy::sketch_placement::{
    DocumentSketchPlacementError, ResolvedDocumentSketch,
};

/// Current concrete datums bound to an immutable snapshot for repeated frame queries.
pub struct BoundSketchFrames<'a> {
    snapshot: &'a DocumentSnapshot,
    datums: &'a WorkPlaneEvaluation,
}

impl BoundSketchFrames<'_> {
    /// Resolve one frame without repeating the model comparison.
    pub fn resolve(
        &self,
        id: DocumentSketchId,
    ) -> Result<SketchPlane, DocumentSketchPlacementError> {
        self.snapshot
            .resolve_sketch_plane_with_replay_datums(id, self.datums)
    }
}

enum RequiredSolve {
    FullyConstrained,
    Converged,
}

impl DocumentSnapshot {
    /// Verify concrete datums once for repeated queries.
    pub fn bind_sketch_frames<'a>(
        &'a self,
        datums: &'a WorkPlaneEvaluation,
    ) -> Result<BoundSketchFrames<'a>, SketchError> {
        datums.require_model_source(&self.to_part_eval_snapshot())?;
        Ok(BoundSketchFrames {
            snapshot: self,
            datums,
        })
    }

    /// Resolve a sketch against one ordered part replay.
    pub fn resolve_sketch_plane_with_datums(
        &self,
        id: DocumentSketchId,
        datums: &WorkPlaneEvaluation,
    ) -> Result<SketchPlane, DocumentSketchPlacementError> {
        self.to_part_eval_snapshot()
            .resolve_sketch_plane_with_datums(id, datums)
    }

    pub(crate) fn resolve_sketch_plane_with_replay_datums(
        &self,
        id: DocumentSketchId,
        datums: &WorkPlaneEvaluation,
    ) -> Result<SketchPlane, DocumentSketchPlacementError> {
        let placed = self
            .sketches
            .get(id)
            .map_err(DocumentSketchPlacementError::Sketch)?;
        placed
            .plane_with_axes(Some(datums), datums)
            .map_err(|cause| DocumentSketchPlacementError::Plane {
                sketch: id,
                cause: cause.into(),
            })
    }

    /// Resolve current placement from this immutable owner.
    pub fn resolve_sketch_plane(
        &self,
        id: DocumentSketchId,
    ) -> Result<SketchPlane, DocumentSketchPlacementError> {
        self.to_part_eval_snapshot().resolve_sketch_plane(id)
    }

    /// Check whether resolving a sketch needs feature-derived frames.
    pub fn sketch_plane_needs_work_geometry(
        &self,
        id: DocumentSketchId,
    ) -> Result<bool, SketchError> {
        self.to_part_eval_snapshot()
            .sketch_plane_needs_work_geometry(id)
    }

    /// Check the placement and point reads of a sketch summary.
    pub fn sketch_inspection_needs_work_geometry(
        &self,
        id: DocumentSketchId,
    ) -> Result<bool, SketchError> {
        self.to_part_eval_snapshot()
            .sketch_inspection_needs_work_geometry(id)
    }

    /// Resolve placement with the current injected axis catalogue.
    pub fn resolve_sketch_plane_with_axes(
        &self,
        id: DocumentSketchId,
        axes: &dyn SketchAxisResolver,
    ) -> Result<SketchPlane, DocumentSketchPlacementError> {
        self.to_part_eval_snapshot()
            .resolve_sketch_plane_with_axes(id, axes)
    }

    /// Require a current available frame and a fully constrained solve before feature use.
    pub fn require_resolved_sketch(
        &self,
        id: DocumentSketchId,
    ) -> Result<ResolvedDocumentSketch<'_>, DocumentSketchPlacementError> {
        let plane = self.resolve_sketch_plane(id)?;
        let points = self
            .resolve_sketch_projected_points(id)
            .map_err(DocumentSketchPlacementError::Sketch)?;
        self.verified_sketch(id, plane, points, RequiredSolve::FullyConstrained)
    }

    /// Resolve current solved geometry for profile use, including free variables.
    pub fn require_converged_resolved_sketch(
        &self,
        id: DocumentSketchId,
    ) -> Result<ResolvedDocumentSketch<'_>, DocumentSketchPlacementError> {
        let plane = self.resolve_sketch_plane(id)?;
        let points = self
            .resolve_sketch_projected_points(id)
            .map_err(DocumentSketchPlacementError::Sketch)?;
        self.verified_sketch(id, plane, points, RequiredSolve::Converged)
    }

    /// Resolve converged geometry with the current named Part placement.
    pub fn require_converged_resolved_sketch_with_datums(
        &self,
        id: DocumentSketchId,
        datums: &WorkPlaneEvaluation,
    ) -> Result<ResolvedDocumentSketch<'_>, DocumentSketchPlacementError> {
        datums
            .require_frame_source(&self.to_part_eval_snapshot(), id)
            .map_err(DocumentSketchPlacementError::Sketch)?;
        let plane = self.resolve_sketch_plane_with_replay_datums(id, datums)?;
        let points = self
            .resolve_sketch_projected_points_with_datums(id, datums)
            .map_err(DocumentSketchPlacementError::Sketch)?;
        self.verified_sketch(id, plane, points, RequiredSolve::Converged)
    }

    /// Verify a wrapped cylindrical sketch has converged geometry without resolving a planar frame.
    pub fn require_converged_wrapped_sketch(
        &self,
        id: DocumentSketchId,
    ) -> Result<(&PlacedSketch, &SketchSolveDiagnostics), DocumentSketchPlacementError> {
        let sketch = self
            .sketches
            .get(id)
            .map_err(DocumentSketchPlacementError::Sketch)?;
        if !sketch.is_wrapped_cylinder() {
            return Err(DocumentSketchPlacementError::Sketch(
                SketchError::Definition(format!(
                    "sketch {id:?}: expected wrapped cylindrical placement"
                )),
            ));
        }
        let projections = Ok(Vec::new());
        let verification = sketch
            .require_converged_with_projection_inputs(&self.parameters, &projections)
            .map_err(DocumentSketchPlacementError::Verification)?;
        Ok((sketch, verification))
    }

    fn verified_sketch(
        &self,
        id: DocumentSketchId,
        plane: SketchPlane,
        points: Vec<SketchPoint2D>,
        requirement: RequiredSolve,
    ) -> Result<ResolvedDocumentSketch<'_>, DocumentSketchPlacementError> {
        let sketch = self
            .sketches
            .get(id)
            .map_err(DocumentSketchPlacementError::Sketch)?;
        let projections = Ok(points);
        let verification = match requirement {
            RequiredSolve::FullyConstrained => sketch
                .require_fully_constrained_with_projection_inputs(&self.parameters, &projections),
            RequiredSolve::Converged => {
                sketch.require_converged_with_projection_inputs(&self.parameters, &projections)
            }
        }
        .map_err(DocumentSketchPlacementError::Verification)?;
        Ok(ResolvedDocumentSketch {
            sketch,
            plane,
            verification,
        })
    }
}
