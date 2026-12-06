// SPDX-License-Identifier: GPL-2.0-only
//! Associative construction frames from Go work_plane.go/work_plane_defs.go, aa8297d1.

mod collection;
mod construction;
mod extended;
mod face_reference;
mod go_prism_frame;
pub use extended::{
    WorkPlaneEdgeReference, WorkPlaneExtendedDefinition, WorkPlaneExtendedRecipe,
    WorkPlaneExtendedResolver, WorkPlaneSurfaceReference, WorkPlaneTopologyRef,
    WorkPlaneVertexReference,
};
pub use face_reference::WorkPlaneFaceReference;
mod recipe;
pub use super::work_geometry::WorkGeometryError as WorkPlaneError;
pub use super::work_geometry::WorkGeometryEvaluation as WorkPlaneEvaluation;
use super::{
    AuthoredFeature, FeatureId, work_axis::WorkAxisReferenceExt,
    work_geometry::WorkPointReferenceExt,
};
use crate::{parameter::ParameterCollection, sketch::SketchPlane};
pub use collection::{WorkPlaneFeatureRecipe, WorkPlaneProgramRecipe, WorkPlaneProgramRecipeError};
pub use recipe::{WorkPlaneDefinitionRecipe, WorkPlaneRecipe};

/// Origin construction frames, independent of collection positions or wire strings.
pub use crate::document_sketch::WorkPlaneOrigin;

/// References resolve by stable feature identity, never by nearest geometry.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum WorkPlaneReference {
    Origin(WorkPlaneOrigin),
    Feature(FeatureId),
    Face(WorkPlaneFaceReference),
    /// A migrated Go prism face using the Go surface frame convention (#3882).
    GoPrismFace(WorkPlaneFaceReference),
}

/// Source-compatible length used by plane offsets and datum point coordinates.
pub use super::work_geometry::DatumLength as WorkPlaneDistance;

/// Source-compatible name for the single ordered datum definition.
pub use super::work_geometry::WorkGeometryDefinition as WorkPlaneDefinition;

/// Project-owned seam for current plane, axis, and point inputs to construction frames.
pub trait WorkPlaneResolver {
    /// Resolve one available current line; example: `resolver.axis(FeatureId(1))?`.
    fn axis(&self, feature: FeatureId) -> Result<super::work_axis::WorkAxisLine, WorkPlaneError>;
    /// Resolve one available current frame; example: `resolver.plane(FeatureId(1))?`.
    fn plane(&self, feature: FeatureId) -> Result<SketchPlane, WorkPlaneError>;
    /// Resolve a complete current face name; example: `resolver.face(&reference)?`.
    fn face(&self, reference: &WorkPlaneFaceReference) -> Result<SketchPlane, WorkPlaneError> {
        Err(unavailable_face(reference))
    }
    /// Resolve one available current position; example: `resolver.point(FeatureId(2))?`.
    fn point(&self, feature: FeatureId) -> Result<[f64; 3], WorkPlaneError>;
    /// Resolve a named vertex or circular edge center; example: `resolver.topology_origin(&reference)?`.
    fn topology_origin(
        &self,
        reference: &crate::document_sketch::SketchFrameTopologyOrigin,
    ) -> Result<[f64; 3], WorkPlaneError> {
        Err(unavailable_topology_origin(reference))
    }
}

pub(crate) fn unavailable_topology_origin(
    reference: &crate::document_sketch::SketchFrameTopologyOrigin,
) -> WorkPlaneError {
    WorkPlaneError::BodyReference(format!(
        "topology origin key {:?}: expected a current named-topology resolver",
        reference.key()
    ))
}

pub(crate) fn unavailable_face(reference: &WorkPlaneFaceReference) -> WorkPlaneError {
    WorkPlaneError::BodyReference(format!(
        "face key {:?}: expected a current named-face resolver",
        reference.key()
    ))
}

pub(crate) fn to_sketch_plane_lookup_error(
    error: WorkPlaneError,
) -> crate::document_sketch::SketchPlaneLookupError {
    use crate::document_sketch::SketchPlaneLookupError;
    match error {
        WorkPlaneError::Frame(cause) => SketchPlaneLookupError::Frame(cause),
        WorkPlaneError::Unavailable { feature, expected } => {
            SketchPlaneLookupError::Unavailable { feature, expected }
        }
        WorkPlaneError::BodyReference(cause) => SketchPlaneLookupError::BodyReference(cause),
        other => SketchPlaneLookupError::Other(oblikovati_foundation::SharedCause::new(other)),
    }
}

impl From<crate::document_sketch::SketchPlaneLookupError> for WorkPlaneError {
    fn from(error: crate::document_sketch::SketchPlaneLookupError) -> Self {
        use crate::document_sketch::SketchPlaneLookupError;
        match error {
            SketchPlaneLookupError::Frame(cause) => Self::Frame(cause),
            SketchPlaneLookupError::Unavailable { feature, expected } => {
                Self::Unavailable { feature, expected }
            }
            SketchPlaneLookupError::BodyReference(cause) => Self::BodyReference(cause),
            SketchPlaneLookupError::Other(cause) => cause
                .as_error()
                .downcast_ref::<WorkPlaneError>()
                .cloned()
                .unwrap_or_else(|| Self::BodyReference(cause.to_string())),
        }
    }
}

impl WorkPlaneDefinition {
    /// Evaluate exact construction coordinates without consulting display geometry; example: `definition.evaluate(&parameters, &resolver)?`.
    pub fn evaluate(
        self,
        parameters: &ParameterCollection<u64>,
        resolver: &impl WorkPlaneResolver,
    ) -> Result<SketchPlane, WorkPlaneError> {
        match self {
            Self::Fixed(plane) => Ok(plane),
            Self::AtAngleAboutAxis(source) => line_angle_frame(source, parameters, resolver),
            Self::ThroughTwoAxes(axes) => two_axis_frame(axes, resolver),
            Self::NormalToAxis(source) => normal_axis_frame(source, resolver),
            Self::LineThroughPoint(source) => line_point_frame(source, resolver),
            Self::ThroughThreePoints(points) => three_point_frame(points, resolver),
            Self::Offset { base, distance } => shifted_frame(
                base.frame(resolver)?,
                plane_offset_value(distance, parameters)?,
            ),
            Self::ParallelThroughPoint(source) => repositioned_frame(
                source.base.frame(resolver)?,
                source.point.position(resolver)?,
            ),
            Self::WorkPlaneExtended(definition) => definition.evaluate_plain(parameters, resolver),
            _ => Err(WorkPlaneError::NonPlane(Box::new(self))),
        }
    }
}

impl AuthoredFeature<WorkPlaneDefinition> {
    /// Build an entry with definition-derived footprints; example: `AuthoredFeature::work_plane(id, "Offset", definition)`.
    pub fn work_plane(id: FeatureId, name: &str, definition: WorkPlaneDefinition) -> Self {
        Self::datum(id, name, definition)
    }
}

fn shifted_frame(plane: SketchPlane, distance: f64) -> Result<SketchPlane, WorkPlaneError> {
    let mut recipe = plane.recipe();
    let normal = plane.normal();
    recipe.origin = std::array::from_fn(|axis| recipe.origin[axis] + normal[axis] * distance);
    SketchPlane::from_recipe(recipe, plane.options()).map_err(|cause| WorkPlaneError::Frame(cause.into()))
}

fn plane_offset_value(
    distance: WorkPlaneDistance,
    parameters: &ParameterCollection<u64>,
) -> Result<f64, WorkPlaneError> {
    distance.resolve(parameters).map_err(plane_length_error)
}
fn plane_length_error(error: super::work_geometry::DatumLengthError) -> WorkPlaneError {
    match error {
        super::work_geometry::DatumLengthError::Parameter(cause) => {
            WorkPlaneError::Parameter(cause)
        }
        super::work_geometry::DatumLengthError::Quantity {
            parameter,
            quantity,
        } => WorkPlaneError::Offset {
            parameter,
            quantity,
        },
    }
}

impl WorkPlaneReference {
    /// Resolve the current base frame; example: `reference.frame(&evaluation)?`.
    pub fn frame(self, resolver: &impl WorkPlaneResolver) -> Result<SketchPlane, WorkPlaneError> {
        match self {
            Self::Origin(origin) => Ok(origin.plane()),
            Self::Feature(id) => resolver.plane(id),
            Self::Face(reference) => resolver.face(&reference),
            Self::GoPrismFace(reference) => {
                go_prism_frame::go_prism_frame(resolver.face(&reference)?)
            }
        }
    }
}
fn repositioned_frame(
    plane: SketchPlane,
    position: [f64; 3],
) -> Result<SketchPlane, WorkPlaneError> {
    let mut recipe = plane.recipe();
    recipe.origin = position;
    SketchPlane::from_recipe(recipe, plane.options()).map_err(|cause| WorkPlaneError::Frame(cause.into()))
}

fn three_point_frame(
    points: [super::work_geometry::WorkPointReference; 3],
    resolver: &impl WorkPlaneResolver,
) -> Result<SketchPlane, WorkPlaneError> {
    SketchPlane::through_points(
        points[0].position(resolver)?,
        points[1].position(resolver)?,
        points[2].position(resolver)?,
        Default::default(),
    )
    .map_err(|cause| WorkPlaneError::Frame(cause.into()))
}

fn line_point_frame(
    source: super::work_geometry::WorkPlaneLinePoint,
    resolver: &impl WorkPlaneResolver,
) -> Result<SketchPlane, WorkPlaneError> {
    let line = source.line.line(resolver)?;
    SketchPlane::through_line_and_point(
        line.origin(),
        line.direction(),
        source.point.position(resolver)?,
        Default::default(),
    )
    .map_err(|cause| WorkPlaneError::Frame(cause.into()))
}

fn normal_axis_frame(
    source: super::work_geometry::WorkPlaneLinePoint,
    resolver: &impl WorkPlaneResolver,
) -> Result<SketchPlane, WorkPlaneError> {
    let normal = source.line.line(resolver)?.direction();
    let origin = source.point.position(resolver)?;
    SketchPlane::from_origin_normal(origin, normal, Default::default())
        .map_err(|cause| WorkPlaneError::Frame(cause.into()))
}

fn two_axis_frame(
    axes: [super::work_axis::WorkAxisReference; 2],
    resolver: &impl WorkPlaneResolver,
) -> Result<SketchPlane, WorkPlaneError> {
    let first = axes[0].line(resolver)?;
    let second = axes[1].line(resolver)?;
    SketchPlane::from_axis_directions(
        first.origin(),
        first.direction(),
        second.direction(),
        Default::default(),
    )
    .map_err(|cause| WorkPlaneError::Frame(cause.into()))
}

fn line_angle_frame(
    source: super::work_geometry::WorkPlaneLineAngle,
    parameters: &ParameterCollection<u64>,
    resolver: &impl WorkPlaneResolver,
) -> Result<SketchPlane, WorkPlaneError> {
    let line = source.line.line(resolver)?;
    let base = source.base.frame(resolver)?;
    let radians = source.angle.resolve(parameters)?;
    base.at_angle_about_axis(line.origin(), line.direction(), radians)
        .map_err(|cause| WorkPlaneError::Frame(cause.into()))
}
