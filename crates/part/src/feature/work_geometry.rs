// SPDX-License-Identifier: GPL-2.0-only
//! One ordered datum program; kind-specific views do not own a second graph or ID allocator.
mod angle;
pub use angle::{DatumAngle, DatumAngleError};
mod display;
mod error;
mod evaluate;
mod length;
mod metadata;
mod orientation;
pub use display::WorkPlaneDisplaySettings;
mod point;
mod reads;
pub(crate) use reads::{coordinate_keys, plane_key};
mod result;
mod visibility;
pub use super::work_plane::{
    PartFeatureProgramRecipe as WorkGeometryProgramRecipe,
    PartFeatureProgramRecipeError as WorkGeometryProgramRecipeError,
};
use super::{
    AuthoredFeature, FeatureId, FeatureReplayError, FeatureSequence, work_axis::WorkAxisLine,
    work_plane::WorkPlaneReference,
};
use crate::parameter::ParameterCollection;
pub use error::{WorkGeometryError, WorkGeometryKindMismatch};
pub use evaluate::WorkGeometryEvaluation;
pub(crate) use evaluate::{DatumFaceResolver, EvaluatedSketchFrames, reads_body_place};
pub use length::{DatumLength, DatumLengthError};
pub use point::{
    WorkAxisPoints, WorkPointCoordinateError, WorkPointReference, WorkPointReferenceExt,
};
pub(crate) use point::{resolve_position, validate_position};

/// A plane inherits the current base axes and the current point position.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkPlaneThroughPoint {
    pub base: WorkPlaneReference,
    pub point: WorkPointReference,
}

/// One current line reference and one current point reference; the definition selects the plane construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkPlaneLinePoint {
    pub line: super::work_axis::WorkAxisReference,
    pub point: WorkPointReference,
}

/// Current axis and base-plane references with one authored angular source.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkPlaneLineAngle {
    pub line: super::work_axis::WorkAxisReference,
    pub base: WorkPlaneReference,
    pub angle: DatumAngle,
}

/// Legacy source name for the common part feature definition.
pub use super::part::PartFeatureDefinition as WorkGeometryDefinition;
impl AuthoredFeature<WorkGeometryDefinition> {
    /// Attribute one authored datum in the common program; example: `AuthoredFeature::datum(id, "Point", definition)`.
    pub fn datum(id: FeatureId, name: &str, definition: WorkGeometryDefinition) -> Self {
        let reads = definition.reads();
        Self::new(id, name, definition, reads)
    }
    /// Add a checked line axis to the same permanent namespace; example: `AuthoredFeature::work_axis(id, "Spindle", axis)`.
    pub fn work_axis(id: FeatureId, name: &str, axis: WorkAxisLine) -> Self {
        Self::datum(id, name, WorkGeometryDefinition::Axis(axis))
    }
}
impl WorkGeometryDefinition {
    /// Classify an authored work point, axis, or plane; example: `definition.is_authored_datum()`.
    pub fn is_authored_datum(&self) -> bool {
        use WorkGeometryDefinition::*;
        matches!(
            self,
            Axis(_)
                | AxisThroughPoints(_)
                | WorkAxis(_)
                | Point(_)
                | PointAtReference(_)
                | WorkPoint(_)
        ) || self.is_authored_plane()
    }

    fn is_authored_plane(&self) -> bool {
        use WorkGeometryDefinition::*;
        matches!(
            self,
            Fixed(_)
                | Offset { .. }
                | ParallelThroughPoint(_)
                | ThroughThreePoints(_)
                | LineThroughPoint(_)
                | NormalToAxis(_)
                | ThroughTwoAxes(_)
                | AtAngleAboutAxis(_)
                | WorkPlaneExtended(_)
        )
    }
}
impl FeatureSequence<WorkGeometryDefinition> {
    /// Store one mixed program with versioned datum kinds; example: `sequence.work_geometry_recipe()?`.
    pub fn work_geometry_recipe(
        &self,
    ) -> Result<WorkGeometryProgramRecipe, WorkGeometryProgramRecipeError> {
        self.work_plane_recipe()
    }
    /// Restore mixed datums before owner adoption; example: `FeatureSequence::from_work_geometry_recipe(&recipe)?`.
    pub fn from_work_geometry_recipe(
        recipe: &WorkGeometryProgramRecipe,
    ) -> Result<Self, WorkGeometryProgramRecipeError> {
        Self::from_work_plane_recipe(recipe)
    }
    /// Compare exact ordered datum sources and metadata; example: `baseline.same_work_geometry_recipe(&candidate)`.
    pub fn same_work_geometry_recipe(&self, other: &Self) -> bool {
        self.same_work_plane_recipe(other)
    }
    /// Query current planes through the single mixed evaluator; example: `sequence.evaluate_work_planes(&parameters)?`.
    pub fn evaluate_work_planes(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<WorkGeometryEvaluation, FeatureReplayError> {
        self.evaluate_work_geometry(parameters)
    }
}
impl crate::document_sketch::SketchAxisResolver for WorkGeometryEvaluation {
    fn frame_topology_origin(
        &self,
        reference: &crate::document_sketch::SketchFrameTopologyOrigin,
    ) -> Result<[f64; 3], crate::sketch::SketchError> {
        self.sketch_frame_origin(reference)
            .map_err(|cause| crate::sketch::SketchError::Definition(cause.to_string()))
    }
    fn frame_origin(
        &self,
        reference: WorkPointReference,
    ) -> Result<[f64; 3], crate::sketch::SketchError> {
        reference
            .position(self)
            .map_err(|cause| crate::sketch::SketchError::Definition(cause.to_string()))
    }
    fn axis_direction(&self, feature: FeatureId) -> Result<[f64; 3], crate::sketch::SketchError> {
        self.axis(feature)
            .map(WorkAxisLine::direction)
            .map_err(|cause| crate::sketch::SketchError::Definition(cause.to_string()))
    }
}
