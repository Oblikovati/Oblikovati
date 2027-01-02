// SPDX-License-Identifier: GPL-2.0-only
//! Datum point projection into placed sketches against an immutable Part replay.

use crate::{
    eval_source::PartEvalSnapshot as DocumentSnapshot,
    feature::{
        FeatureReadFootprint, FeatureReadKey, FeatureReplayError,
        work_geometry::{WorkGeometryEvaluation, WorkPointReference, WorkPointReferenceExt},
    },
    sketch_placement::DocumentSketchPlacementError,
};
use oblikovati_sketch::{
    DocumentSketchId, PlacedSketch, SketchEntityId, SketchError, SketchPoint2D,
};

/// Current analytic projection inputs; no solver seed or last-good source is stored.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSketchPointProjection {
    pub reference: WorkPointReference,
    pub model_position: [f64; 3],
    pub local_position: [f64; 2],
    pub reads: FeatureReadFootprint,
}

pub(crate) fn project_placed_points_with_datums(
    placed: &PlacedSketch,
    datums: &WorkGeometryEvaluation,
) -> Result<Vec<SketchPoint2D>, SketchError> {
    placed.resolve_point_projections_with(|reference, anchor| {
        projection_anchor(placed, datums, reference, anchor)
    })
}

fn project_placed_points_from_result(
    placed: &PlacedSketch,
    datums: Result<&WorkGeometryEvaluation, &FeatureReplayError>,
) -> Result<Vec<SketchPoint2D>, SketchError> {
    placed.resolve_point_projections_with(|reference, anchor| {
        let datums = datums.map_err(|cause| SketchError::ProjectionSource {
            point: anchor,
            cause: oblikovati_foundation::SharedCause::new(DocumentSketchPlacementError::Replay(
                cause.clone(),
            )),
        })?;
        projection_anchor(placed, datums, reference, anchor)
    })
}

impl DocumentSnapshot {
    /// The datums of this snapshot, with the body places of the last evaluation (#4430).
    pub(crate) fn current_datums(&self) -> Result<WorkGeometryEvaluation, FeatureReplayError> {
        let replayed = self
            .effective_work_geometry()
            .evaluate_work_geometry_with_sketches(&self.parameters, &self.sketches);
        replayed.map(|datums| datums.with_sketch_frames(&self.sketch_frames))
    }

    /// Resolve projection inputs from one ordered part replay.
    pub fn resolve_sketch_projected_points_with_datums(
        &self,
        id: DocumentSketchId,
        datums: &WorkGeometryEvaluation,
    ) -> Result<Vec<SketchPoint2D>, SketchError> {
        let placed = self.sketches.get(id)?;
        project_placed_points_with_datums(placed, datums)
    }

    /// Project a datum through the same part replay as the sketch placement.
    pub fn project_datum_point_into_sketch_with_datums(
        &self,
        sketch: DocumentSketchId,
        reference: WorkPointReference,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedSketchPointProjection, DocumentSketchPlacementError> {
        let placed = self
            .sketches
            .get(sketch)
            .map_err(DocumentSketchPlacementError::Sketch)?;
        project_current_point(placed, datums, reference)
    }

    /// Resolve saved anchors from the current immutable owner.
    pub fn resolve_sketch_projected_points(
        &self,
        id: DocumentSketchId,
    ) -> Result<Vec<SketchPoint2D>, SketchError> {
        let placed = self.sketches.get(id)?;
        // A replay of the datums is not free, and most sketches have no projected point.
        if placed.point_projections().is_empty() {
            return Ok(Vec::new());
        }
        let datums = self.current_datums();
        project_placed_points_from_result(placed, datums.as_ref())
    }

    /// Resolve only selected projection anchors while retaining errors from those sources.
    pub fn resolve_selected_sketch_projections(
        &self,
        sketch: DocumentSketchId,
        anchors: &[SketchEntityId],
    ) -> Result<Vec<SketchPoint2D>, SketchError> {
        let placed = self.sketches.get(sketch)?;
        let datums = self.current_datums();
        placed.resolve_selected_projections_with(anchors, |reference, anchor| {
            let eval = datums
                .as_ref()
                .map_err(|c| projection_replay_err(anchor, c))?;
            projection_anchor(placed, eval, reference, anchor)
        })
    }

    /// Project a current datum point into a current sketch frame without requiring a solved sketch.
    pub fn project_datum_point_into_sketch(
        &self,
        sketch: DocumentSketchId,
        reference: WorkPointReference,
    ) -> Result<ResolvedSketchPointProjection, DocumentSketchPlacementError> {
        let datums = self
            .current_datums()
            .map_err(DocumentSketchPlacementError::Replay)?;
        self.project_datum_point_into_sketch_with_datums(sketch, reference, &datums)
    }

    pub(crate) fn projected_points_with_datums(
        &self,
        id: DocumentSketchId,
        datums: &WorkGeometryEvaluation,
    ) -> Result<Vec<SketchPoint2D>, SketchError> {
        let placed = self.sketches.get(id)?;
        project_placed_points_with_datums(placed, datums)
    }
}

fn projection_replay_err(
    point: SketchEntityId,
    cause: &crate::feature::FeatureReplayError,
) -> SketchError {
    SketchError::ProjectionSource {
        point,
        cause: oblikovati_foundation::SharedCause::new(DocumentSketchPlacementError::Replay(
            cause.clone(),
        )),
    }
}

fn project_current_point(
    placed: &PlacedSketch,
    datums: &WorkGeometryEvaluation,
    reference: WorkPointReference,
) -> Result<ResolvedSketchPointProjection, DocumentSketchPlacementError> {
    let plane = resolve_placed_plane(placed, datums)?;
    let model_position = resolve_projection_source(placed.id(), reference, datums)?;
    let local_position = plane
        .to_sketch(model_position)
        .map_err(DocumentSketchPlacementError::Sketch)?;
    let reads = projection_reads(placed, reference);
    Ok(ResolvedSketchPointProjection {
        reference,
        model_position,
        local_position,
        reads,
    })
}

fn resolve_placed_plane(
    placed: &PlacedSketch,
    datums: &WorkGeometryEvaluation,
) -> Result<crate::sketch::SketchPlane, DocumentSketchPlacementError> {
    placed
        .plane_with_axes(Some(datums), datums)
        .map_err(|cause| DocumentSketchPlacementError::Plane {
            sketch: placed.id(),
            cause: cause.into(),
        })
}

fn resolve_projection_source(
    sketch: DocumentSketchId,
    reference: WorkPointReference,
    datums: &WorkGeometryEvaluation,
) -> Result<[f64; 3], DocumentSketchPlacementError> {
    reference
        .position(datums)
        .map_err(|cause| DocumentSketchPlacementError::Point {
            sketch,
            reference,
            cause: Box::new(cause),
        })
}

fn projection_reads(placed: &PlacedSketch, reference: WorkPointReference) -> FeatureReadFootprint {
    let mut keys = placed.placement_read_keys();
    keys.push(FeatureReadKey::Sketch(placed.id().0));
    if let WorkPointReference::Feature(feature) = reference {
        keys.push(FeatureReadKey::Feature(feature));
    }
    FeatureReadFootprint::new(keys, false)
}

fn projection_anchor(
    placed: &PlacedSketch,
    datums: &WorkGeometryEvaluation,
    reference: WorkPointReference,
    anchor: SketchEntityId,
) -> Result<SketchPoint2D, SketchError> {
    project_current_point(placed, datums, reference)
        .map(|projection| SketchPoint2D {
            id: anchor,
            position: projection.local_position,
        })
        .map_err(|cause| SketchError::ProjectionSource {
            point: anchor,
            cause: oblikovati_foundation::SharedCause::new(cause),
        })
}
