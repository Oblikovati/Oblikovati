// SPDX-License-Identifier: GPL-2.0-only

use super::result::WorkGeometryResult;
use super::{WorkGeometryDefinition as WorkPlaneDefinition, WorkGeometryError as WorkPlaneError};
mod face;
pub(crate) use face::DatumFaceResolver;
mod freshness;
mod queries;
mod sketch_frames;
use crate::{
    feature::{
        FeatureHealthRecord, FeatureId, FeatureReplayController, FeatureReplayError,
        FeatureReplayRange, FeatureReplayStep, FeatureSequence,
    },
    kernel::body_queries::attached_place::AttachedPlace,
    parameter::ParameterCollection,
};
pub(crate) use sketch_frames::{EvaluatedSketchFrames, reads_body_place};
use std::collections::BTreeMap;

/// Current validated construction frames plus complete replay health, without stale fallback.
#[derive(Clone, Debug, Default)]
pub struct WorkGeometryEvaluation {
    datums: BTreeMap<FeatureId, WorkGeometryResult>,
    /// The state of each point that is attached to a curve or a surface (#4430).
    attached: BTreeMap<FeatureId, AttachedPlace>,
    sketch_faces: sketch_frames::SketchFaces,
    sketch_frame_origins: sketch_frames::SketchFrameOrigins,
    source_evidence: Option<freshness::EvaluationSource>,
    pub health: Vec<FeatureHealthRecord<WorkPlaneError>>,
}

impl FeatureSequence<WorkPlaneDefinition> {
    /// Evaluate current construction frames in recipe order; example: `sequence.evaluate_work_planes(&parameters)?`.
    pub fn evaluate_work_geometry(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<WorkGeometryEvaluation, FeatureReplayError> {
        let mut evaluation = self.evaluate_work_geometry_unbound(parameters)?;
        evaluation.bind_datum_source(self, parameters);
        Ok(evaluation)
    }

    pub(crate) fn evaluate_work_geometry_unbound(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<WorkGeometryEvaluation, FeatureReplayError> {
        self.evaluate_work_geometry_internal(parameters, None)
    }

    /// Evaluate the work-geometry program with access to document sketches for sketch-referenced datums.
    pub fn evaluate_work_geometry_with_sketches(
        &self,
        parameters: &ParameterCollection<u64>,
        sketches: &crate::document_sketch::DocumentSketches,
    ) -> Result<WorkGeometryEvaluation, FeatureReplayError> {
        self.evaluate_work_geometry_internal(parameters, Some(sketches))
    }

    fn evaluate_work_geometry_internal(
        &self,
        parameters: &ParameterCollection<u64>,
        sketches: Option<&crate::document_sketch::DocumentSketches>,
    ) -> Result<WorkGeometryEvaluation, FeatureReplayError> {
        let range = FeatureReplayRange {
            start: 0,
            end: self.effective_end(),
        };
        self.validate_work_plane_reads()?;
        let mut controller =
            FeatureReplayController::new_with_parameters(self, range, vec![], parameters)?;
        let mut evaluation = WorkGeometryEvaluation::default();
        evaluation.replay(self, parameters, sketches, &mut controller)?;
        evaluation.health = controller.finish()?;
        Ok(evaluation)
    }

    pub(crate) fn validate_work_plane_reads(&self) -> Result<(), FeatureReplayError> {
        for feature in self.features() {
            let reads = feature.definition().reads();
            let missing: Vec<_> = reads
                .keys()
                .difference(feature.reads().keys())
                .copied()
                .collect();
            if !missing.is_empty() {
                return Err(FeatureReplayError::Footprint {
                    feature: feature.id(),
                    missing,
                });
            }
        }
        Ok(())
    }
}

impl WorkGeometryEvaluation {
    pub(crate) fn insert_evaluated_plane(
        &mut self,
        id: FeatureId,
        feature: &crate::feature::AuthoredFeature<WorkPlaneDefinition>,
        plane: crate::sketch::SketchPlane,
    ) -> Result<(), WorkPlaneError> {
        let datum = WorkGeometryResult::Plane(plane).with_plane_orientation(feature)?;
        self.datums.insert(id, datum);
        Ok(())
    }
    pub(crate) fn insert_evaluated_axis(
        &mut self,
        id: FeatureId,
        axis: crate::feature::work_axis::WorkAxisLine,
    ) {
        self.datums.insert(id, WorkGeometryResult::Axis(axis));
    }
    pub(crate) fn insert_evaluated_point(&mut self, id: FeatureId, point: [f64; 3]) {
        self.datums.insert(id, WorkGeometryResult::Point(point));
    }
    pub(crate) fn insert_attached_point(&mut self, id: FeatureId, place: AttachedPlace) {
        self.insert_evaluated_point(id, place.position);
        self.attached.insert(id, place);
    }
    /// Where the attached point `id` is on its parent; example: `datums.attached_place(id)`.
    pub(crate) fn attached_place(&self, id: FeatureId) -> Option<&AttachedPlace> {
        self.attached.get(&id)
    }
    pub(crate) fn insert_evaluated_ucs(
        &mut self,
        id: FeatureId,
        frame: crate::feature::ucs::ResolvedUcs,
    ) {
        self.datums.insert(id, WorkGeometryResult::Ucs(frame));
    }
    pub(crate) fn insert_sketch_face(
        &mut self,
        reference: &crate::feature::work_plane::WorkPlaneFaceReference,
        plane: crate::sketch::SketchPlane,
    ) {
        self.sketch_faces
            .insert(reference.key().to_vec(), Ok(plane));
    }
    pub(crate) fn replace_sketch_frame_origins(
        &mut self,
        origins: BTreeMap<Vec<u8>, Result<[f64; 3], WorkPlaneError>>,
    ) {
        self.sketch_frame_origins = origins;
    }
    pub(crate) fn replace_sketch_faces(
        &mut self,
        faces: BTreeMap<Vec<u8>, Result<crate::sketch::SketchPlane, WorkPlaneError>>,
    ) {
        self.sketch_faces = faces;
    }
    fn replay(
        &mut self,
        sequence: &FeatureSequence<WorkPlaneDefinition>,
        parameters: &ParameterCollection<u64>,
        sketches: Option<&crate::document_sketch::DocumentSketches>,
        controller: &mut FeatureReplayController<'_, WorkPlaneDefinition, WorkPlaneError>,
    ) -> Result<(), FeatureReplayError> {
        while let Some(step) = controller.advance()? {
            if let FeatureReplayStep::Evaluate(id) = step {
                let outcome = self.evaluate_entry_with_sketches(sequence, id, parameters, sketches);
                controller.record_result(id, outcome)?;
            }
        }
        Ok(())
    }
    fn evaluate_entry_with_sketches(
        &mut self,
        sequence: &FeatureSequence<WorkPlaneDefinition>,
        id: FeatureId,
        parameters: &ParameterCollection<u64>,
        sketches: Option<&crate::document_sketch::DocumentSketches>,
    ) -> Result<(), WorkPlaneError> {
        if let Some(sketches) = sketches
            && let Ok(feature) = sequence.get(id)
            && !feature.plane_display_settings().holds_frame()
            && let Some(plane) = try_eval_normal_to_curve(feature, sketches)?
        {
            return self.insert_evaluated_plane(id, feature, plane);
        }
        self.evaluate_entry(sequence, id, parameters)
    }
    pub(crate) fn evaluate_entry(
        &mut self,
        sequence: &FeatureSequence<WorkPlaneDefinition>,
        id: FeatureId,
        parameters: &ParameterCollection<u64>,
    ) -> Result<(), WorkPlaneError> {
        self.evaluate_entry_with_topology(
            sequence,
            id,
            parameters,
            &|reference| Err(crate::feature::work_plane::unavailable_face(reference)),
            &|reference| {
                Err(crate::feature::work_plane::unavailable_topology_origin(
                    reference,
                ))
            },
        )
    }
    pub(crate) fn evaluate_entry_with_topology<F: FaceResolverFn, T: TopologyOriginFn>(
        &mut self,
        sequence: &FeatureSequence<WorkPlaneDefinition>,
        id: FeatureId,
        parameters: &ParameterCollection<u64>,
        resolve_face: &F,
        resolve_topology: &T,
    ) -> Result<(), WorkPlaneError> {
        let feature = lookup_datum_feature(sequence, id)?;
        let resolver = face::DatumTopologyResolver {
            datums: self,
            resolve_face,
            resolve_topology,
        };
        let datum =
            WorkGeometryResult::evaluate(feature.placed_definition()?, parameters, &resolver)?;
        self.datums
            .insert(id, datum.with_plane_orientation(feature)?);
        Ok(())
    }
}

pub(crate) trait FaceResolverFn:
    Fn(
    &crate::feature::work_plane::WorkPlaneFaceReference,
) -> Result<crate::sketch::SketchPlane, WorkPlaneError>
{
}

impl<
    F: Fn(
        &crate::feature::work_plane::WorkPlaneFaceReference,
    ) -> Result<crate::sketch::SketchPlane, WorkPlaneError>,
> FaceResolverFn for F
{
}

pub(crate) trait TopologyOriginFn:
    Fn(&crate::document_sketch::SketchFrameTopologyOrigin) -> Result<[f64; 3], WorkPlaneError>
{
}

impl<T: Fn(&crate::document_sketch::SketchFrameTopologyOrigin) -> Result<[f64; 3], WorkPlaneError>>
    TopologyOriginFn for T
{
}

fn lookup_datum_feature(
    sequence: &FeatureSequence<WorkPlaneDefinition>,
    id: FeatureId,
) -> Result<&crate::feature::AuthoredFeature<WorkPlaneDefinition>, WorkPlaneError> {
    let feature = sequence.get(id).map_err(|_| WorkPlaneError::Unavailable {
        feature: id,
        expected: "datum",
    })?;
    feature.validate_plane_metadata()?;
    reject_body_feature_as_datum(id, feature.definition())?;
    Ok(feature)
}

fn is_body_feature(def: &WorkPlaneDefinition) -> bool {
    use WorkPlaneDefinition as D;
    matches!(
        def,
        D::SketchPrism(_)
            | D::SketchSweep(_)
            | D::SketchLoft(_)
            | D::SketchRevolve(_)
            | D::DeleteBody(_)
            | D::Fillet(_)
            | D::Chamfer(_)
            | D::Hole(_)
            | D::MoveBody(_)
            | D::Mirror(_)
            | D::CircularPattern(_)
            | D::RectangularPattern(_)
            | D::SketchDrivenPattern(_)
    )
}

fn reject_body_feature_as_datum(
    id: FeatureId,
    def: &WorkPlaneDefinition,
) -> Result<(), WorkPlaneError> {
    if is_body_feature(def) {
        return Err(WorkPlaneError::Kind(super::WorkGeometryKindMismatch {
            feature: id,
            expected: "datum",
            actual: "body feature",
        }));
    }
    Ok(())
}

fn try_eval_normal_to_curve(
    feature: &crate::feature::AuthoredFeature<WorkPlaneDefinition>,
    sketches: &crate::document_sketch::DocumentSketches,
) -> Result<Option<crate::sketch::SketchPlane>, WorkPlaneError> {
    let WorkPlaneDefinition::WorkPlaneExtended(def) = feature.definition() else {
        return Ok(None);
    };
    let crate::feature::work_plane::WorkPlaneExtendedDefinition::NormalToCurveAtPoint {
        sketch,
        curve,
        at_end,
    } = def.as_ref()
    else {
        return Ok(None);
    };
    feature.validate_plane_metadata()?;
    eval_normal_to_curve_plane(sketches, *sketch, *curve, *at_end).map(Some)
}

fn frame_def_err(msg: String) -> WorkPlaneError {
    WorkPlaneError::Frame(crate::sketch::SketchError::Definition(msg))
}

fn eval_normal_to_curve_plane(
    sketches: &crate::document_sketch::DocumentSketches,
    sketch: oblikovati_sketch::DocumentSketchId,
    curve: oblikovati_sketch::SketchEntityId,
    at_end: bool,
) -> Result<crate::sketch::SketchPlane, WorkPlaneError> {
    let spatial = sketches
        .spatial(sketch)
        .ok_or_else(|| frame_def_err(format!("spatial sketch {sketch:?}: expected 3D sketch")))?;
    let helix = spatial.helix(curve).ok_or_else(|| {
        frame_def_err(format!(
            "spatial sketch {sketch:?} curve {curve:?}: expected helix"
        ))
    })?;
    let (origin, normal) = helix.endpoint(at_end).map_err(frame_def_err)?;
    crate::sketch::SketchPlane::from_origin_normal(origin, normal, Default::default())
        .map_err(WorkPlaneError::Frame)
}
