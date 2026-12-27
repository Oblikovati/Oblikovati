// SPDX-License-Identifier: GPL-2.0-only
//! Work axes that follow planes, points, and entities of the body (#4425).
use super::WorkAxisLine;
use crate::feature::{
    FeatureReadFootprint,
    work_geometry::{WorkGeometryError, plane_key},
    work_plane::{
        PlainPlaneResolver, WorkPlaneEdgeReference, WorkPlaneExtendedResolver, WorkPlaneReference,
        WorkPlaneReferenceExt, WorkPlaneResolver, WorkPlaneSurfaceReference, WorkPlaneTopologyRef,
        WorkPlaneVertexReference,
    },
};

/// The inputs of a work axis that keeps its link to other geometry.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum WorkAxisConstruction {
    /// The line that two planes have in common.
    TwoPlanes([WorkPlaneReference; 2]),
    /// The normal of a plane through a point.
    NormalToPlane {
        plane: WorkPlaneReference,
        point: WorkPlaneVertexReference,
    },
    /// A line through a point, parallel to another line.
    ParallelToLine {
        line: WorkPlaneEdgeReference,
        point: WorkPlaneVertexReference,
    },
    /// A straight edge, or the center axis of a circular or elliptical edge.
    Edge(WorkPlaneTopologyRef),
    /// The center axis of a cylinder, a cone, a torus, or a revolved face.
    RevolvedFace(WorkPlaneSurfaceReference),
}

impl WorkAxisConstruction {
    /// Calculate the line; example: `construction.evaluate(&resolver)?`.
    pub fn evaluate(
        &self,
        resolver: &impl WorkPlaneExtendedResolver,
    ) -> Result<WorkAxisLine, WorkGeometryError> {
        match self {
            Self::Edge(edge) => resolver.edge_axis(edge),
            Self::RevolvedFace(face) => resolver.revolved_face_axis(face),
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
            Self::NormalToPlane { plane, point } => WorkAxisLine::normal_to_plane_through_point(
                plane.clone().frame(resolver)?,
                point.resolve(resolver)?,
            ),
            Self::ParallelToLine { line, point } => WorkAxisLine::parallel_to_line_through_point(
                line.resolve(resolver)?,
                point.resolve(resolver)?,
            ),
            Self::Edge(_) | Self::RevolvedFace(_) => unreachable!(),
        })
    }

    /// Calculate a line that needs no body; example: `construction.evaluate_plain(&resolver)?`.
    pub fn evaluate_plain(
        &self,
        resolver: &impl WorkPlaneResolver,
    ) -> Result<WorkAxisLine, WorkGeometryError> {
        self.evaluate(&PlainPlaneResolver(resolver))
    }

    /// The features that the axis follows; example: `construction.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let keys = match self {
            Self::TwoPlanes(planes) => planes.iter().filter_map(plane_key).collect(),
            Self::NormalToPlane { plane, point } => plane_key(plane)
                .into_iter()
                .chain(point.read_key())
                .collect(),
            Self::ParallelToLine { line, point } => line
                .read_key()
                .into_iter()
                .chain(point.read_key())
                .collect(),
            Self::Edge(edge) => vec![crate::feature::FeatureReadKey::Feature(edge.source())],
            Self::RevolvedFace(face) => vec![face.read_key()],
        };
        FeatureReadFootprint::new(keys, false)
    }

    /// True when the axis needs an entity of a body; example: `construction.requires_topology()`.
    pub fn requires_topology(&self) -> bool {
        match self {
            Self::TwoPlanes(planes) => planes.iter().any(WorkPlaneReference::is_face),
            Self::NormalToPlane { plane, point } => plane.is_face() || point.requires_topology(),
            Self::ParallelToLine { line, point } => {
                line.requires_topology() || point.requires_topology()
            }
            Self::Edge(_) | Self::RevolvedFace(_) => true,
        }
    }
}

#[cfg(test)]
#[path = "construction_tests.rs"]
mod tests;
