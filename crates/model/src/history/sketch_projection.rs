// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig bridge for sketch point projections over `oblikovati-part`.

use super::{DocumentSketchPlacementError, DocumentSnapshot};
use crate::{
    document_sketch::{DocumentSketchId, PlacedSketch, PlacedSketchHealth, SketchProjectionInputs},
    feature::{
        FeatureReplayError,
        work_geometry::{WorkGeometryEvaluation, WorkPointReference},
    },
    sketch::{SketchEntityId, SketchError, SketchPoint2D},
};
use oblikovati_part::legacy::eval_source::PartEvalSource;
pub use oblikovati_part::legacy::sketch_projection::ResolvedSketchPointProjection;

pub(super) struct CurrentSketchProjectionInputs {
    datums: Result<WorkGeometryEvaluation, FeatureReplayError>,
}

impl CurrentSketchProjectionInputs {
    pub fn new(snapshot: &DocumentSnapshot) -> Self {
        Self {
            datums: snapshot
                .effective_work_geometry()
                .evaluate_work_geometry_with_sketches(&snapshot.parameters, &snapshot.sketches),
        }
    }
}

impl SketchProjectionInputs for CurrentSketchProjectionInputs {
    fn points(&self, placed: &PlacedSketch) -> Result<Vec<SketchPoint2D>, SketchError> {
        BorrowedSketchProjectionInputs {
            datums: self.datums.as_ref(),
        }
        .points(placed)
    }
}

pub(super) struct BorrowedSketchProjectionInputs<'a> {
    datums: Result<&'a WorkGeometryEvaluation, &'a FeatureReplayError>,
}

impl<'a> BorrowedSketchProjectionInputs<'a> {
    pub(super) fn from_datums(datums: &'a WorkGeometryEvaluation) -> Self {
        Self { datums: Ok(datums) }
    }
}

impl SketchProjectionInputs for BorrowedSketchProjectionInputs<'_> {
    fn points(&self, placed: &PlacedSketch) -> Result<Vec<SketchPoint2D>, SketchError> {
        let datums = match self.datums {
            Ok(datums) => datums,
            Err(cause) => {
                let first_anchor = placed
                    .point_projections()
                    .first()
                    .map_or(SketchEntityId(0), |b| b.anchor);
                return Err(SketchError::ProjectionSource {
                    point: first_anchor,
                    cause: oblikovati_foundation::SharedCause::new(
                        DocumentSketchPlacementError::Replay(cause.clone()),
                    ),
                });
            }
        };
        placed.resolve_point_projections_with(|reference, anchor| {
            let mut snap = oblikovati_part::legacy::eval_source::PartEvalSnapshot::default();
            snap.sketches = crate::document_sketch::DocumentSketches::default();
            project_anchor(placed, datums, reference, anchor)
        })
    }
}

fn project_anchor(
    placed: &PlacedSketch,
    datums: &WorkGeometryEvaluation,
    reference: WorkPointReference,
    anchor: SketchEntityId,
) -> Result<SketchPoint2D, SketchError> {
    use crate::feature::work_geometry::WorkPointReferenceExt;
    let sketch = placed.id();
    let plane = placed
        .plane_with_axes(Some(datums), datums)
        .map_err(|cause| SketchError::ProjectionSource {
            point: anchor,
            cause: oblikovati_foundation::SharedCause::new(DocumentSketchPlacementError::Plane {
                sketch,
                cause: cause.into(),
            }),
        })?;
    let model_position = reference.position(datums).map_err(|cause| {
        SketchError::ProjectionSource {
            point: anchor,
            cause: oblikovati_foundation::SharedCause::new(DocumentSketchPlacementError::Point {
                sketch,
                reference,
                cause: Box::new(cause),
            }),
        }
    })?;
    let local_position = plane
        .to_sketch(model_position)
        .map_err(|cause| SketchError::ProjectionSource {
            point: anchor,
            cause: oblikovati_foundation::SharedCause::new(DocumentSketchPlacementError::Sketch(
                cause,
            )),
        })?;
    Ok(SketchPoint2D {
        id: anchor,
        position: local_position,
    })
}

impl DocumentSnapshot {
    /// Inspect sketch health with projection inputs from one part replay.
    pub fn document_sketch_health_with_datums(
        &self,
        id: DocumentSketchId,
        datums: &WorkGeometryEvaluation,
    ) -> Result<PlacedSketchHealth<'_>, SketchError> {
        if self.sketch_plane_needs_work_geometry(id)? {
            datums.require_frame_source(&self.to_part_eval_snapshot(), id)?;
        }
        let placed = self.sketches.get(id)?;
        let projections = self.resolve_sketch_projected_points_with_datums(id, datums);
        Ok(placed.health_with_projection_inputs(&self.parameters, &projections))
    }

    /// Resolve projection inputs from one ordered part replay.
    pub fn resolve_sketch_projected_points_with_datums(
        &self,
        id: DocumentSketchId,
        datums: &WorkGeometryEvaluation,
    ) -> Result<Vec<SketchPoint2D>, SketchError> {
        self.to_part_eval_snapshot()
            .resolve_sketch_projected_points_with_datums(id, datums)
    }

    /// Project a datum through the same part replay as the sketch placement.
    pub fn project_datum_point_into_sketch_with_datums(
        &self,
        sketch: DocumentSketchId,
        reference: WorkPointReference,
        datums: &WorkGeometryEvaluation,
    ) -> Result<ResolvedSketchPointProjection, DocumentSketchPlacementError> {
        self.to_part_eval_snapshot()
            .project_datum_point_into_sketch_with_datums(sketch, reference, datums)
    }

    /// Inspect retained solve evidence against current parameters and projected anchors.
    pub fn document_sketch_health(
        &self,
        id: DocumentSketchId,
    ) -> Result<PlacedSketchHealth<'_>, SketchError> {
        let placed = self.sketches.get(id)?;
        let projections = self.resolve_sketch_projected_points(id);
        Ok(placed.health_with_projection_inputs(&self.parameters, &projections))
    }

    /// Resolve saved anchors from the current immutable owner.
    pub fn resolve_sketch_projected_points(
        &self,
        id: DocumentSketchId,
    ) -> Result<Vec<SketchPoint2D>, SketchError> {
        self.to_part_eval_snapshot()
            .resolve_sketch_projected_points(id)
    }

    /// Resolve only selected projection anchors while retaining errors from those sources.
    pub fn resolve_selected_sketch_projections(
        &self,
        sketch: DocumentSketchId,
        anchors: &[SketchEntityId],
    ) -> Result<Vec<SketchPoint2D>, SketchError> {
        self.to_part_eval_snapshot()
            .resolve_selected_sketch_projections(sketch, anchors)
    }

    /// Project a current datum point into a current sketch frame without requiring a solved sketch.
    pub fn project_datum_point_into_sketch(
        &self,
        sketch: DocumentSketchId,
        reference: WorkPointReference,
    ) -> Result<ResolvedSketchPointProjection, DocumentSketchPlacementError> {
        self.to_part_eval_snapshot()
            .project_datum_point_into_sketch(sketch, reference)
    }
}
