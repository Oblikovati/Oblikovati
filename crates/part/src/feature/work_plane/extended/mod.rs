// SPDX-License-Identifier: GPL-2.0-only
//! Topology-aware associative Work Plane definitions (Program v68, Source v58, #3918).

mod eval;
mod placed;

pub(in crate::feature) use eval::PlainPlaneResolver;
pub use eval::WorkPlaneExtendedResolver;
pub use placed::{PlacedPlane, PlaneSource};

use super::{WorkPlaneError, WorkPlaneFaceReference, WorkPlaneReference, WorkPlaneReferenceExt};
use crate::{
    feature::{
        FeatureId, FeatureReadFootprint, FeatureReadKey,
        ucs_member::UcsPlane,
        work_axis::{WorkAxisLine, WorkAxisReference, WorkAxisReferenceExt},
        work_geometry::{DatumAngle, plane_key},
    },
    identity::{ReferenceEnvelope, topology_reference_document},
};

/// Durable B-rep subentity reference (edge kind 2 or vertex kind 3) with source producer ID.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "TopologyRefWire", into = "TopologyRefWire")]
pub struct WorkPlaneTopologyRef {
    key: Vec<u8>,
    source: FeatureId,
    kind: u8,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TopologyRefWire {
    key: Vec<u8>,
    kind: u8,
}

impl WorkPlaneTopologyRef {
    /// Validate a semantic B-rep vertex reference (kind 3); example: `WorkPlaneTopologyRef::vertex(key)?`.
    pub fn vertex(key: Vec<u8>) -> Result<Self, String> {
        Self::new(key, 3)
    }

    /// Validate a semantic B-rep edge reference (kind 2); example: `WorkPlaneTopologyRef::edge(key)?`.
    pub fn edge(key: Vec<u8>) -> Result<Self, String> {
        Self::new(key, 2)
    }

    fn new(key: Vec<u8>, expected_kind: u8) -> Result<Self, String> {
        topology_reference_document(&key)?;
        let envelope = ReferenceEnvelope::decode(&key).map_err(|cause| cause.to_string())?;
        if envelope.kind != u32::from(expected_kind) {
            return Err(format!(
                "topology key {key:?} kind {}: expected kind {expected_kind}",
                envelope.kind
            ));
        }
        Ok(Self {
            source: FeatureId(envelope.context),
            key,
            kind: expected_kind,
        })
    }

    /// Borrow the raw semantic reference key; example: `reference.key()`.
    pub fn key(&self) -> &[u8] {
        &self.key
    }

    /// Identify the feature that produced this entity; example: `reference.source()`.
    pub fn source(&self) -> FeatureId {
        self.source
    }
}

impl TryFrom<TopologyRefWire> for WorkPlaneTopologyRef {
    type Error = String;
    fn try_from(wire: TopologyRefWire) -> Result<Self, Self::Error> {
        if !matches!(wire.kind, 2 | 3) {
            return Err(format!(
                "work-plane topology ref kind {}: expected edge 2 or vertex 3",
                wire.kind
            ));
        }
        Self::new(wire.key, wire.kind)
    }
}

impl From<WorkPlaneTopologyRef> for TopologyRefWire {
    fn from(reference: WorkPlaneTopologyRef) -> Self {
        Self {
            key: reference.key,
            kind: reference.kind,
        }
    }
}

/// Point reference for extended work-plane constructors (datum point or B-rep vertex).
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum WorkPlaneVertexReference {
    Origin,
    WorkPoint(FeatureId),
    TopologyVertex(WorkPlaneTopologyRef),
}

impl WorkPlaneVertexReference {
    pub(in crate::feature) fn read_key(&self) -> Option<FeatureReadKey> {
        match self {
            Self::Origin => None,
            Self::WorkPoint(id) => Some(FeatureReadKey::Feature(*id)),
            Self::TopologyVertex(reference) => Some(FeatureReadKey::Feature(reference.source())),
        }
    }

    pub(in crate::feature) fn requires_topology(&self) -> bool {
        matches!(self, Self::TopologyVertex(_))
    }

    /// Resolve to a concrete 3D point; example: `reference.resolve(&resolver)?`.
    pub fn resolve(
        &self,
        resolver: &impl WorkPlaneExtendedResolver,
    ) -> Result<[f64; 3], WorkPlaneError> {
        match self {
            Self::Origin => Ok([0.0; 3]),
            Self::WorkPoint(id) => resolver.point(*id),
            Self::TopologyVertex(reference) => resolver.topology_vertex(reference),
        }
    }
}

/// Line reference for extended work-plane constructors (origin axis, work axis, or straight edge).
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum WorkPlaneEdgeReference {
    OriginX,
    OriginY,
    OriginZ,
    /// A work point at an intersection had the older name in its saved recipe.
    #[serde(alias = "Feature")]
    WorkAxis(FeatureId),
    TopologyEdge(WorkPlaneTopologyRef),
}

impl WorkPlaneEdgeReference {
    pub(in crate::feature) fn read_key(&self) -> Option<FeatureReadKey> {
        match self {
            Self::OriginX | Self::OriginY | Self::OriginZ => None,
            Self::WorkAxis(id) => Some(FeatureReadKey::Feature(*id)),
            Self::TopologyEdge(reference) => Some(FeatureReadKey::Feature(reference.source())),
        }
    }

    pub(in crate::feature) fn requires_topology(&self) -> bool {
        matches!(self, Self::TopologyEdge(_))
    }

    /// Resolve to an exact unit line; example: `reference.resolve(&resolver)?`.
    pub fn resolve(
        &self,
        resolver: &impl WorkPlaneExtendedResolver,
    ) -> Result<WorkAxisLine, WorkPlaneError> {
        match self {
            Self::OriginX => WorkAxisReference::OriginX.line(resolver),
            Self::OriginY => WorkAxisReference::OriginY.line(resolver),
            Self::OriginZ => WorkAxisReference::OriginZ.line(resolver),
            Self::WorkAxis(id) => resolver.axis(*id),
            Self::TopologyEdge(reference) => resolver.topology_edge(reference),
        }
    }
}

/// Analytic curved face reference for torus midplane and tangent work planes.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorkPlaneSurfaceReference {
    pub face: WorkPlaneFaceReference,
}

impl WorkPlaneSurfaceReference {
    pub(in crate::feature) fn read_key(&self) -> FeatureReadKey {
        FeatureReadKey::Feature(self.face.source())
    }
}

/// Extended work-plane constructors supporting midplanes, B-rep vertices/edges, torus, and tangency.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum WorkPlaneExtendedDefinition {
    MidplaneTwoPlanes {
        first: WorkPlaneReference,
        second: WorkPlaneReference,
    },
    ThreePoints {
        points: [WorkPlaneVertexReference; 3],
    },
    ParallelThroughPoint {
        base: WorkPlaneReference,
        point: WorkPlaneVertexReference,
    },
    NormalToAxisThroughPoint {
        axis: WorkPlaneEdgeReference,
        point: WorkPlaneVertexReference,
    },
    /// Through a line and a point beside it.
    LineAndPoint {
        line: WorkPlaneEdgeReference,
        point: WorkPlaneVertexReference,
    },
    AngleToPlaneAroundEdge {
        base: WorkPlaneReference,
        edge: WorkPlaneEdgeReference,
        angle: DatumAngle,
    },
    TwoCoplanarEdges {
        first: WorkPlaneEdgeReference,
        second: WorkPlaneEdgeReference,
    },
    MidplaneOfTorus {
        surface: WorkPlaneSurfaceReference,
    },
    TangentThroughEdge {
        surface: WorkPlaneSurfaceReference,
        edge: WorkPlaneEdgeReference,
    },
    TangentThroughPoint {
        surface: WorkPlaneSurfaceReference,
        point: WorkPlaneVertexReference,
    },
    TangentParallelToPlane {
        surface: WorkPlaneSurfaceReference,
        plane: WorkPlaneReference,
    },
    /// Normal to any edge of a body at a point of the edge.
    NormalToEdgeAtPoint {
        edge: WorkPlaneTopologyRef,
        point: WorkPlaneVertexReference,
    },
    NormalToCurveAtPoint {
        sketch: crate::document_sketch::DocumentSketchId,
        curve: crate::sketch::SketchEntityId,
        at_end: bool,
    },
    /// A plane of a user coordinate system (#4432).
    OfUcs {
        ucs: FeatureId,
        plane: UcsPlane,
    },
    /// A frame that a view gave (#4430).
    Placed(PlacedPlane),
}

/// Versioned persisted source recipe for extended work-plane definitions (Source v58 / Program v68).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkPlaneExtendedRecipe {
    pub definition: WorkPlaneExtendedDefinition,
}

impl WorkPlaneExtendedDefinition {
    /// True for a plane with a frame from a view; example: `definition.is_placed()`.
    pub fn is_placed(&self) -> bool {
        matches!(self, Self::Placed(_))
    }

    /// Capture authored source recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> WorkPlaneExtendedRecipe {
        WorkPlaneExtendedRecipe {
            definition: self.clone(),
        }
    }

    /// Restore and validate an extended recipe; example: `WorkPlaneExtendedDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: WorkPlaneExtendedRecipe) -> Result<Self, WorkPlaneError> {
        if let Self::AngleToPlaneAroundEdge { angle, .. } = &recipe.definition {
            angle.validate_source()?;
        }
        if let Self::Placed(placed) = &recipe.definition {
            placed.plane()?;
        }
        Ok(recipe.definition)
    }

    /// Attribute all feature and parameter dependencies; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = Vec::new();
        self.push_plane_reads(&mut keys);
        self.push_surface_reads(&mut keys);
        FeatureReadFootprint::new(keys, false)
    }

    fn push_plane_reads(&self, keys: &mut Vec<FeatureReadKey>) {
        match self {
            Self::MidplaneTwoPlanes { first, second } => {
                keys.extend(plane_key(first).into_iter().chain(plane_key(second)));
            }
            Self::ThreePoints { points } => {
                keys.extend(points.iter().filter_map(WorkPlaneVertexReference::read_key));
            }
            Self::ParallelThroughPoint { base, point } => {
                keys.extend(plane_key(base).into_iter().chain(point.read_key()));
            }
            Self::NormalToAxisThroughPoint { axis: line, point }
            | Self::LineAndPoint { line, point } => {
                keys.extend(line.read_key().into_iter().chain(point.read_key()));
            }
            _ => self.push_edge_plane_reads(keys),
        }
    }

    fn push_edge_plane_reads(&self, keys: &mut Vec<FeatureReadKey>) {
        match self {
            Self::AngleToPlaneAroundEdge { base, edge, angle } => {
                keys.extend(plane_key(base).into_iter().chain(edge.read_key()));
                keys.extend(angle.parameter_id().map(FeatureReadKey::Parameter));
            }
            Self::TwoCoplanarEdges { first, second } => {
                keys.extend(first.read_key().into_iter().chain(second.read_key()));
            }
            Self::NormalToEdgeAtPoint { edge, point } => push_key_pair(
                keys,
                FeatureReadKey::Feature(edge.source()),
                point.read_key(),
            ),
            Self::NormalToCurveAtPoint { sketch, .. } => {
                keys.push(FeatureReadKey::Sketch(sketch.0))
            }
            _ => {}
        }
    }

    fn push_surface_reads(&self, keys: &mut Vec<FeatureReadKey>) {
        match self {
            Self::OfUcs { ucs, .. } => keys.push(FeatureReadKey::Feature(*ucs)),
            Self::MidplaneOfTorus { surface } => keys.push(surface.read_key()),
            Self::TangentThroughEdge { surface, edge } => {
                push_key_pair(keys, surface.read_key(), edge.read_key())
            }
            Self::TangentThroughPoint { surface, point } => {
                push_key_pair(keys, surface.read_key(), point.read_key())
            }
            Self::TangentParallelToPlane { surface, plane } => {
                push_key_pair(keys, surface.read_key(), plane_key(plane))
            }
            _ => {}
        }
    }

    fn follows_no_body(&self) -> bool {
        self.is_placed() || matches!(self, Self::NormalToCurveAtPoint { .. } | Self::OfUcs { .. })
    }

    /// Report whether replay must resolve named B-rep entities on a solid body.
    pub fn requires_topology(&self) -> bool {
        match self {
            Self::MidplaneTwoPlanes { first, second } => first.is_face() || second.is_face(),
            Self::ThreePoints { points } => points.iter().any(|p| p.requires_topology()),
            Self::ParallelThroughPoint { base, point } => {
                base.is_face() || point.requires_topology()
            }
            Self::NormalToAxisThroughPoint { axis: line, point }
            | Self::LineAndPoint { line, point } => {
                line.requires_topology() || point.requires_topology()
            }
            Self::AngleToPlaneAroundEdge { base, edge, .. } => {
                base.is_face() || edge.requires_topology()
            }
            Self::TwoCoplanarEdges { first, second } => {
                first.requires_topology() || second.requires_topology()
            }
            _ => !self.follows_no_body(),
        }
    }

    /// Compare authored recipe bits exactly; example: `before.same_recipe(&after)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::AngleToPlaneAroundEdge {
                    base: b1,
                    edge: e1,
                    angle: a1,
                },
                Self::AngleToPlaneAroundEdge {
                    base: b2,
                    edge: e2,
                    angle: a2,
                },
            ) => b1 == b2 && e1 == e2 && a1.same_recipe(*a2),
            _ => self == other,
        }
    }
}

fn push_key_pair(
    keys: &mut Vec<FeatureReadKey>,
    first: FeatureReadKey,
    second: Option<FeatureReadKey>,
) {
    keys.push(first);
    keys.extend(second);
}
