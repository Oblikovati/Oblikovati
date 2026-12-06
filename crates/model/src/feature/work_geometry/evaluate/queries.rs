// SPDX-License-Identifier: GPL-2.0-only
use super::{WorkGeometryEvaluation, WorkPlaneError};
use crate::feature::work_geometry::{WorkGeometryKindMismatch, result::WorkGeometryResult};
use crate::feature::{FeatureId, work_axis::WorkAxisLine, work_plane::WorkPlaneResolver};
use crate::sketch::SketchPlane;

impl WorkPlaneResolver for WorkGeometryEvaluation {
    fn axis(&self, feature: FeatureId) -> Result<WorkAxisLine, WorkPlaneError> {
        WorkGeometryEvaluation::axis(self, feature)
    }
    fn point(&self, feature: FeatureId) -> Result<[f64; 3], WorkPlaneError> {
        WorkGeometryEvaluation::point(self, feature)
    }
    fn plane(&self, feature: FeatureId) -> Result<SketchPlane, WorkPlaneError> {
        self.resolve_kind(feature, "plane", project_plane)
    }
    fn face(
        &self,
        reference: &crate::feature::work_plane::WorkPlaneFaceReference,
    ) -> Result<SketchPlane, WorkPlaneError> {
        self.sketch_faces
            .get(reference.key())
            .cloned()
            .unwrap_or_else(|| Err(crate::feature::work_plane::unavailable_face(reference)))
    }
    fn topology_origin(
        &self,
        reference: &crate::document_sketch::SketchFrameTopologyOrigin,
    ) -> Result<[f64; 3], WorkPlaneError> {
        self.sketch_frame_origin(reference)
    }
}

impl crate::document_sketch::SketchPlaneResolver for WorkGeometryEvaluation {
    fn resolve_plane(
        &self,
        feature: FeatureId,
    ) -> Result<SketchPlane, crate::document_sketch::SketchPlaneLookupError> {
        WorkPlaneResolver::plane(self, feature)
            .map_err(crate::feature::work_plane::to_sketch_plane_lookup_error)
    }
    fn resolve_face(
        &self,
        reference: &crate::feature::work_plane::WorkPlaneFaceReference,
    ) -> Result<SketchPlane, crate::document_sketch::SketchPlaneLookupError> {
        WorkPlaneResolver::face(self, reference)
            .map_err(crate::feature::work_plane::to_sketch_plane_lookup_error)
    }
}
impl WorkGeometryEvaluation {
    /// Resolve a current exact frame-origin reference; example: `evaluation.sketch_frame_origin(&reference)?`.
    pub fn sketch_frame_origin(
        &self,
        reference: &crate::document_sketch::SketchFrameTopologyOrigin,
    ) -> Result<[f64; 3], WorkPlaneError> {
        self.sketch_frame_origins
            .get(reference.key())
            .cloned()
            .unwrap_or_else(|| {
                Err(WorkPlaneError::BodyReference(format!(
                    "frame origin {:?}: expected current named topology",
                    reference.key()
                )))
            })
    }
    /// Iterate successful current planes by identity; example: `evaluation.planes().count()`.
    pub fn planes(&self) -> impl Iterator<Item = (FeatureId, SketchPlane)> + '_ {
        self.datums
            .iter()
            .filter_map(|(&feature, &datum)| project_plane(datum).map(|plane| (feature, plane)))
    }
    /// Iterate successful current axes by identity; example: `evaluation.axes().count()`.
    pub fn axes(&self) -> impl Iterator<Item = (FeatureId, WorkAxisLine)> + '_ {
        self.datums
            .iter()
            .filter_map(|(&feature, &datum)| project_axis(datum).map(|axis| (feature, axis)))
    }
    /// Iterate successful current work points by identity; example: `evaluation.points().count()`.
    pub fn points(&self) -> impl Iterator<Item = (FeatureId, [f64; 3])> + '_ {
        self.datums
            .iter()
            .filter_map(|(&feature, &datum)| project_point(datum).map(|point| (feature, point)))
    }
    /// Resolve one current line by stable identity; example: `evaluation.axis(FeatureId(3))?`.
    pub fn axis(&self, feature: FeatureId) -> Result<WorkAxisLine, WorkPlaneError> {
        self.resolve_kind(feature, "axis", project_axis)
    }
    /// Resolve one current position by stable identity; example: `evaluation.point(FeatureId(1))?`.
    pub fn point(&self, feature: FeatureId) -> Result<[f64; 3], WorkPlaneError> {
        self.resolve_kind(feature, "point", project_point)
    }
    /// Resolve one current User Coordinate System frame; example: `evaluation.ucs(FeatureId(1))?`.
    pub fn ucs(
        &self,
        feature: FeatureId,
    ) -> Result<crate::feature::ucs::ResolvedUcs, WorkPlaneError> {
        self.resolve_kind(feature, "ucs", project_ucs)
    }
    /// Iterate successful current UCS frames by identity; example: `evaluation.ucs_frames().count()`.
    pub fn ucs_frames(
        &self,
    ) -> impl Iterator<Item = (FeatureId, crate::feature::ucs::ResolvedUcs)> + '_ {
        self.datums
            .iter()
            .filter_map(|(&feature, &datum)| project_ucs(datum).map(|frame| (feature, frame)))
    }
    fn resolve_kind<T>(
        &self,
        feature: FeatureId,
        expected: &'static str,
        project: fn(WorkGeometryResult) -> Option<T>,
    ) -> Result<T, WorkPlaneError> {
        let datum = self
            .datums
            .get(&feature)
            .copied()
            .ok_or(WorkPlaneError::Unavailable { feature, expected })?;
        project(datum).ok_or(WorkPlaneError::Kind(WorkGeometryKindMismatch {
            feature,
            expected,
            actual: datum.kind(),
        }))
    }
}
fn project_plane(datum: WorkGeometryResult) -> Option<SketchPlane> {
    match datum {
        WorkGeometryResult::Plane(plane) => Some(plane),
        _ => None,
    }
}
fn project_axis(datum: WorkGeometryResult) -> Option<WorkAxisLine> {
    match datum {
        WorkGeometryResult::Axis(axis) => Some(axis),
        _ => None,
    }
}
fn project_point(datum: WorkGeometryResult) -> Option<[f64; 3]> {
    match datum {
        WorkGeometryResult::Point(point) => Some(point),
        _ => None,
    }
}
fn project_ucs(datum: WorkGeometryResult) -> Option<crate::feature::ucs::ResolvedUcs> {
    match datum {
        WorkGeometryResult::Ucs(ucs) => Some(ucs),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planes_include_only_evaluated_plane_results_in_identity_order() {
        let mut result = WorkGeometryEvaluation::default();
        result
            .datums
            .insert(FeatureId(9), WorkGeometryResult::Plane(SketchPlane::xz()));
        result
            .datums
            .insert(FeatureId(3), WorkGeometryResult::Point([0.; 3]));
        result
            .datums
            .insert(FeatureId(2), WorkGeometryResult::Plane(SketchPlane::xy()));
        let planes: Vec<_> = result.planes().collect();
        assert_eq!(
            planes,
            vec![
                (FeatureId(2), SketchPlane::xy()),
                (FeatureId(9), SketchPlane::xz())
            ]
        );
    }
}
