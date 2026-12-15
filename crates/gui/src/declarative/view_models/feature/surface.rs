// SPDX-License-Identifier: GPL-2.0-only
//! GUI view-model DTOs for Part surface, trim, sculpt, and unwrap dialogs (#4308).

use super::HoleOriginPlane;
use oblikovati_foundation::{
    DatumFeatureId as FeatureId, DocumentSketchId, SketchLocalEntityId as SketchEntityId,
    WorkAxisReference,
};
use std::fmt;

/// Continuity condition applied to one boundary edge set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoundaryCondition {
    #[default]
    Free,
    Tangent,
    Smooth,
}

impl BoundaryCondition {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Free => "Contact (G0)",
            Self::Tangent => "Tangent (G1)",
            Self::Smooth => "Smooth (G2)",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Free => "G0",
            Self::Tangent => "G1",
            Self::Smooth => "G2",
        }
    }

    pub const fn index(self) -> usize {
        match self {
            Self::Free => 0,
            Self::Tangent => 1,
            Self::Smooth => 2,
        }
    }

    pub const fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Free),
            1 => Some(Self::Tangent),
            2 => Some(Self::Smooth),
            _ => None,
        }
    }

    pub const fn supports_weight(self) -> bool {
        matches!(self, Self::Tangent | Self::Smooth)
    }
}

/// One curve referenced by a Boundary Patch edge set or guide rail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundaryCurveRef {
    SketchCurve {
        sketch: DocumentSketchId,
        entity: SketchEntityId,
    },
}

impl BoundaryCurveRef {
    pub const fn sketch(self) -> DocumentSketchId {
        match self {
            Self::SketchCurve { sketch, .. } => sketch,
        }
    }

    pub const fn entity(self) -> SketchEntityId {
        match self {
            Self::SketchCurve { entity, .. } => entity,
        }
    }

    pub const fn sort_key(self) -> (u64, u64) {
        (self.sketch().0, self.entity().0)
    }
}

/// One grouped boundary edge selection with continuity condition and weight.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundaryEdgeSet {
    pub edges: Vec<BoundaryCurveRef>,
    pub condition: BoundaryCondition,
    pub weight: f64,
}

/// Extent mode for Extend Surface (`Distance` or `To`).
#[derive(Clone, Debug, PartialEq)]
pub enum ExtendSurfaceExtent {
    Distance(f64),
    To(ExtendSurfaceTermination),
}

impl ExtendSurfaceExtent {
    pub const fn distance_cm(&self) -> Option<f64> {
        match self {
            Self::Distance(cm) => Some(*cm),
            Self::To(_) => None,
        }
    }
}

/// Surface extension method.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExtendSurfaceMethod {
    #[default]
    Extend,
    Stretch,
}

impl ExtendSurfaceMethod {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Extend => "Extend",
            Self::Stretch => "Stretch",
        }
    }
}

impl fmt::Display for ExtendSurfaceMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Origin datum plane used as a `To` termination target for Extend Surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtendSurfaceOriginPlane {
    Xy,
    Xz,
    Yz,
}

/// Termination target when Extend Surface uses the `To` extent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExtendSurfaceTermination {
    Face { body: Vec<u8>, face: Vec<u8> },
    WorkPlane(FeatureId),
    OriginPlane(ExtendSurfaceOriginPlane),
}

/// Target analytic or freeform surface type for Fit Mesh Face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FitMeshFaceType {
    #[default]
    Automatic,
    Plane,
    Cylinder,
    Cone,
    Sphere,
    Torus,
    Freeform,
}

impl FitMeshFaceType {
    pub const ALL: [Self; 7] = [
        Self::Automatic,
        Self::Plane,
        Self::Cylinder,
        Self::Cone,
        Self::Sphere,
        Self::Torus,
        Self::Freeform,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Plane => "Plane",
            Self::Cylinder => "Cylinder",
            Self::Cone => "Cone",
            Self::Sphere => "Sphere",
            Self::Torus => "Torus",
            Self::Freeform => "Freeform",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Automatic => "Auto",
            Self::Plane => "Plane",
            Self::Cylinder => "Cyl",
            Self::Cone => "Cone",
            Self::Sphere => "Sphere",
            Self::Torus => "Torus",
            Self::Freeform => "Free",
        }
    }

    pub const fn index(self) -> usize {
        match self {
            Self::Automatic => 0,
            Self::Plane => 1,
            Self::Cylinder => 2,
            Self::Cone => 3,
            Self::Sphere => 4,
            Self::Torus => 5,
            Self::Freeform => 6,
        }
    }

    pub const fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Automatic),
            1 => Some(Self::Plane),
            2 => Some(Self::Cylinder),
            3 => Some(Self::Cone),
            4 => Some(Self::Sphere),
            5 => Some(Self::Torus),
            6 => Some(Self::Freeform),
            _ => None,
        }
    }
}

impl fmt::Display for FitMeshFaceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Ruled surface construction mode matching the 3 task-dialog type buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RuledSurfaceType {
    #[default]
    Normal,
    Tangent,
    Sweep,
}

impl RuledSurfaceType {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Tangent => "Tangent",
            Self::Sweep => "Sweep",
        }
    }
}

/// Direction reference selected for Sweep (3rd mode) ruled surfaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuledSurfaceVector {
    OriginX,
    OriginY,
    OriginZ,
    WorkAxis(FeatureId),
    Edge { body: Vec<u8>, edge: Vec<u8> },
}

impl RuledSurfaceVector {
    pub const fn from_work_axis_reference(reference: WorkAxisReference) -> Self {
        match reference {
            WorkAxisReference::OriginX => Self::OriginX,
            WorkAxisReference::OriginY => Self::OriginY,
            WorkAxisReference::OriginZ => Self::OriginZ,
            WorkAxisReference::Feature(id) => Self::WorkAxis(id),
        }
    }

    pub const fn origin_direction(&self) -> Option<[f64; 3]> {
        match self {
            Self::OriginX => Some([1.0, 0.0, 0.0]),
            Self::OriginY => Some([0.0, 1.0, 0.0]),
            Self::OriginZ => Some([0.0, 0.0, 1.0]),
            Self::WorkAxis(_) | Self::Edge { .. } => None,
        }
    }

    pub const fn label(&self) -> &'static str {
        match self {
            Self::OriginX => "X Axis",
            Self::OriginY => "Y Axis",
            Self::OriginZ => "Z Axis",
            Self::WorkAxis(_) => "Work Axis",
            Self::Edge { .. } => "Edge",
        }
    }
}

/// Operation mode offered in the Sculpt task dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SculptOperation {
    #[default]
    Fill,
    Remove,
    NewSolid,
}

impl SculptOperation {
    pub fn requires_solid(self) -> bool {
        !matches!(self, Self::NewSolid)
    }
}

impl fmt::Display for SculptOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fill => f.write_str("Fill"),
            Self::Remove => f.write_str("Remove"),
            Self::NewSolid => f.write_str("New Solid"),
        }
    }
}

/// Side choice offered per surface in Sculpt's Side Selection list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SculptSurfaceSide {
    #[default]
    Direction1,
    Direction2,
    Both,
}

impl SculptSurfaceSide {
    pub const ALL: [Self; 3] = [Self::Direction1, Self::Direction2, Self::Both];
}

impl fmt::Display for SculptSurfaceSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Direction1 => f.write_str("Direction 1"),
            Self::Direction2 => f.write_str("Direction 2"),
            Self::Both => f.write_str("Both"),
        }
    }
}

/// One selected bounding surface body and its chosen side direction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SculptSurfaceSelection {
    pub body: Vec<u8>,
    pub side: SculptSurfaceSide,
}

/// Cutting tool reference for trimming an open surface body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SurfaceTrimTool {
    OriginPlane(HoleOriginPlane),
    WorkPlane(FeatureId),
    SurfaceFace { body: Vec<u8>, face: Vec<u8> },
}

/// Which half of the split surface region to remove relative to the cutting tool normal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SurfaceTrimSide {
    #[default]
    Positive,
    Negative,
}

impl SurfaceTrimSide {
    pub fn opposite(self) -> Self {
        match self {
            Self::Positive => Self::Negative,
            Self::Negative => Self::Positive,
        }
    }
}

impl fmt::Display for SurfaceTrimSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Positive => f.write_str("Positive"),
            Self::Negative => f.write_str("Negative"),
        }
    }
}

/// One replacement face reference paired with its owning body reference key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplaceFaceTarget {
    pub body: Vec<u8>,
    pub face: Vec<u8>,
}

/// Orientation alignment applied to the planar unwrapped surface result.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnwrapAlignment {
    #[default]
    OriginXY,
    OriginXZ,
    OriginYZ,
    FlippedXY,
}

impl UnwrapAlignment {
    pub const ALL: [Self; 4] = [
        Self::OriginXY,
        Self::OriginXZ,
        Self::OriginYZ,
        Self::FlippedXY,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::OriginXY => "XY",
            Self::OriginXZ => "XZ",
            Self::OriginYZ => "YZ",
            Self::FlippedXY => "Flip",
        }
    }
}
