// SPDX-License-Identifier: GPL-2.0-only
//! Work axes that follow planes, points, and entities of the body (#4425).
use super::WorkAxisLine;
use crate::feature::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    ucs_member::UcsAxis,
    work_geometry::{DatumLength, WorkGeometryError, coordinate_keys, plane_key, resolve_position},
    work_plane::{
        PlainPlaneResolver, WorkPlaneEdgeReference, WorkPlaneExtendedResolver, WorkPlaneReference,
        WorkPlaneReferenceExt, WorkPlaneResolver, WorkPlaneSurfaceReference, WorkPlaneTopologyRef,
        WorkPlaneVertexReference,
    },
};
use crate::{parameter::ParameterCollection, sketch::SketchPlane, vec3};
use oblikovati_foundation::ANGULAR_TOLERANCE_RAD;

/// The inputs of a work axis that keeps its link to other geometry.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum WorkAxisConstruction {
    /// A line in a known direction; a parameter can give each coordinate of its origin.
    Located {
        origin: [DatumLength; 3],
        direction: [f64; 3],
    },
    /// The line that two planes have in common.
    TwoPlanes([WorkPlaneReference; 2]),
    /// The normal of a plane through a point.
    NormalToPlane {
        plane: WorkPlaneReference,
        point: WorkPlaneVertexReference,
    },
    /// The normal of a flat or a round face through a point (#4432).
    NormalToSurface {
        surface: WorkPlaneSurfaceReference,
        point: WorkPlaneVertexReference,
    },
    /// A line through a point, parallel to another line.
    ParallelToLine {
        line: WorkPlaneEdgeReference,
        point: WorkPlaneVertexReference,
    },
    /// A line from one point to another point.
    TwoPoints([WorkPlaneVertexReference; 2]),
    /// The projection of a line on a plane.
    LineOnPlane {
        line: WorkPlaneEdgeReference,
        plane: WorkPlaneReference,
    },
    /// A straight edge, or the center axis of a circular or elliptical edge.
    Edge(WorkPlaneTopologyRef),
    /// The center axis of a cylinder, a cone, a torus, or a revolved face.
    RevolvedFace(WorkPlaneSurfaceReference),
    /// An axis of a user coordinate system (#4432).
    OfUcs { ucs: FeatureId, axis: UcsAxis },
}

impl WorkAxisConstruction {
    /// Calculate the line; example: `construction.evaluate(&parameters, &resolver)?`.
    pub fn evaluate(
        &self,
        parameters: &ParameterCollection<u64>,
        resolver: &impl WorkPlaneExtendedResolver,
    ) -> Result<WorkAxisLine, WorkGeometryError> {
        match self {
            Self::Located { origin, direction } => located_line(*origin, *direction, parameters),
            Self::Edge(edge) => resolver.edge_axis(edge),
            Self::RevolvedFace(face) => resolver.revolved_face_axis(face),
            Self::OfUcs { ucs, axis } => {
                (resolver.ucs(*ucs)?.axis(*axis)).map_err(WorkGeometryError::BodyReference)
            }
            Self::LineOnPlane { line, plane } => {
                project_line(line.resolve(resolver)?, plane.clone().frame(resolver)?)
            }
            _ => self
                .evaluate_geometric(resolver)
                .and_then(|r| r.map_err(WorkGeometryError::Axis)),
        }
    }

    fn evaluate_geometric(
        &self,
        resolver: &impl WorkPlaneExtendedResolver,
    ) -> Result<Result<WorkAxisLine, super::WorkAxisError>, WorkGeometryError> {
        Ok(match self {
            Self::TwoPlanes([a, b]) => WorkAxisLine::plane_intersection(
                a.clone().frame(resolver)?,
                b.clone().frame(resolver)?,
            ),
            Self::TwoPoints([a, b]) => {
                WorkAxisLine::through_points(a.resolve(resolver)?, b.resolve(resolver)?)
            }
            Self::NormalToSurface { point, .. }
            | Self::NormalToPlane { point, .. }
            | Self::ParallelToLine { point, .. } => {
                self.through_point(point.resolve(resolver)?, resolver)?
            }
            _ => unreachable!("`evaluate` calculates the other lines"),
        })
    }

    fn through_point(
        &self,
        point: [f64; 3],
        resolver: &impl WorkPlaneExtendedResolver,
    ) -> Result<Result<WorkAxisLine, super::WorkAxisError>, WorkGeometryError> {
        Ok(match self {
            Self::NormalToSurface { surface, .. } => {
                Ok(resolver.surface_normal_line(surface, point)?)
            }
            Self::NormalToPlane { plane, .. } => {
                let frame = plane.clone().frame(resolver)?;
                WorkAxisLine::normal_to_plane_through_point(frame, point)
            }
            Self::ParallelToLine { line, .. } => {
                let line = line.resolve(resolver)?;
                WorkAxisLine::parallel_to_line_through_point(line, point)
            }
            _ => unreachable!("only an axis through one point comes here"),
        })
    }

    /// Calculate a line that needs no body; example: `construction.evaluate_plain(&parameters, &resolver)?`.
    pub fn evaluate_plain(
        &self,
        parameters: &ParameterCollection<u64>,
        resolver: &impl WorkPlaneResolver,
    ) -> Result<WorkAxisLine, WorkGeometryError> {
        self.evaluate(parameters, &PlainPlaneResolver(resolver))
    }

    /// The features and the parameters that the axis follows; example: `construction.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let keys = match self {
            Self::Located { origin, .. } => coordinate_keys(origin),
            Self::TwoPlanes(planes) => planes.iter().filter_map(plane_key).collect(),
            Self::TwoPoints(points) => points.iter().filter_map(|it| it.read_key()).collect(),
            Self::NormalToPlane { plane, point } => pair(plane_key(plane), point.read_key()),
            Self::NormalToSurface { surface, point } => {
                pair(Some(surface.read_key()), point.read_key())
            }
            Self::ParallelToLine { line, point } => pair(line.read_key(), point.read_key()),
            Self::LineOnPlane { line, plane } => pair(line.read_key(), plane_key(plane)),
            Self::Edge(edge) => vec![FeatureReadKey::Feature(edge.source())],
            Self::RevolvedFace(face) => vec![face.read_key()],
            Self::OfUcs { ucs, .. } => vec![FeatureReadKey::Feature(*ucs)],
        };
        FeatureReadFootprint::new(keys, false)
    }

    /// True when the axis needs an entity of a body; example: `construction.requires_topology()`.
    pub fn requires_topology(&self) -> bool {
        match self {
            Self::Located { .. } | Self::OfUcs { .. } => false,
            Self::TwoPlanes(planes) => planes.iter().any(WorkPlaneReference::is_face),
            Self::NormalToPlane { plane, point } => plane.is_face() || point.requires_topology(),
            Self::ParallelToLine { line, point } => {
                line.requires_topology() || point.requires_topology()
            }
            Self::TwoPoints(points) => points
                .iter()
                .any(WorkPlaneVertexReference::requires_topology),
            Self::LineOnPlane { line, plane } => line.requires_topology() || plane.is_face(),
            Self::Edge(_) | Self::RevolvedFace(_) | Self::NormalToSurface { .. } => true,
        }
    }
}

fn located_line(
    origin: [DatumLength; 3],
    direction: [f64; 3],
    parameters: &ParameterCollection<u64>,
) -> Result<WorkAxisLine, WorkGeometryError> {
    let origin = resolve_position(origin, parameters)?;
    WorkAxisLine::new(origin, direction).map_err(WorkGeometryError::Axis)
}

fn pair(first: Option<FeatureReadKey>, second: Option<FeatureReadKey>) -> Vec<FeatureReadKey> {
    first.into_iter().chain(second).collect()
}

fn project_line(line: WorkAxisLine, plane: SketchPlane) -> Result<WorkAxisLine, WorkGeometryError> {
    let (normal, direction) = (plane.normal(), line.direction());
    let height = vec3::dot(vec3::sub(line.origin(), plane.recipe().origin), normal);
    let origin = vec3::sub(line.origin(), vec3::scale(normal, height));
    let along = vec3::sub(direction, vec3::scale(normal, vec3::dot(direction, normal)));
    if vec3::norm(along) <= ANGULAR_TOLERANCE_RAD {
        return Err(WorkGeometryError::BodyReference(format!(
            "work axis direction {direction:?}: expected a line that is not normal to the plane"
        )));
    }
    WorkAxisLine::new(origin, along).map_err(WorkGeometryError::Axis)
}

#[cfg(test)]
#[path = "construction_tests.rs"]
mod tests;
