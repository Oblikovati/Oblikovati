// SPDX-License-Identifier: GPL-2.0-only
//! The kinds of Part features and datums that have a vertical slice.
use super::{
    definition_kind::{datum_kind_from_def, solid_kind_from_def},
    registry::spec_for,
};
use super::{surfacing_slices, wire_kinds};
use crate::feature::part::PartFeatureDefinition;
use serde::{Deserialize, Serialize};

/// Exhaustive catalog of every user-facing Part feature and Datum constructor vertical slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PartFeatureKind {
    Extrude,
    Revolve,
    Sweep,
    Loft,
    Fillet,
    Chamfer,
    Draft,
    Hole,
    Shell,
    ThickenOffset,
    Combine,
    Split,
    DirectEdit,
    DeleteFace,
    ReplaceFace,
    Sculpt,
    MoveBody,
    DeleteBody,
    RectangularPattern,
    CircularPattern,
    Mirror,
    WorkPlaneOffset,
    WorkPlaneParallelThroughPoint,
    WorkPlaneThroughThreePoints,
    WorkPlaneLineThroughPoint,
    WorkPlaneNormalToAxis,
    WorkPlaneAtAngleAboutAxis,
    WorkPlaneThroughTwoAxes,
    WorkAxisLine,
    WorkAxisThroughPoints,
    WorkPointCoordinates,
    WorkPointAtReference,
    WorkPlaneMidplane,
    WorkPlaneTangent,
    WorkPlaneTwoEdges,
    WorkPlaneNormalToEdge,
    WorkAxisFromGeometry,
    WorkPointIntersection,
    BoundaryPatch,
    RuledSurface,
    NetworkSurface,
    FillSurface,
    FitSurface,
    BridgeSurface,
    SurfaceOffset,
    SurfaceFillet,
    Trim,
    Extend,
    AlignSurface,
    RebuildSurface,
    FairSurface,
    CvCurve,
    EditPointCurve,
    BlendCurve,
    CvSculpt,
    Deform,
    FreeformBox,
    FreeformPlane,
    FreeformQuadBall,
    ConvertToBaseFeature,
    Mesh,
    Stitch,
    Coil,
    Emboss,
    Rib,
    Unwrap,
    Thread,
    Slot,
    Finish,
    Mark,
    BendPart,
    SketchDrivenPattern,
    Ucs,
    IMate,
    Simplify,
    RepairBodies,
    FitMeshFace,
    CopyObject,
    DerivedPart,
    FreeformCylinder,
    FreeformSphere,
    FreeformTorus,
    RailSurface,
    SquareSurface,
    RevolvedSurface,
    SurfacePrimitive,
    EditCurve,
    KeypointCurve,
    UntrimSurface,
    EditMesh,
    FreeformFace,
    FreeformConvert,
    Decal,
    PlanarizeCurve,
    ProjectCurve,
    CurveFillet,
    SubdivRevolve,
    Detach,
    FreeformThicken,
    FreeformBridge,
    FreeformMirror,
    FreeformInsertEdge,
    FreeformSubdivide,
    FreeformWeldVertices,
    FreeformMakeUniform,
    Attach,
    WorkPlaneFromGeometry,
    WorkPointFromGeometry,
    ContourSections,
    CurveOnSurface,
    SymmetricFillet,
    ReverseSurfaceUv,
    SymmetryPlaneAlign,
    ZeroTransforms,
    ObjectCopy,
    ObjectMirror,
    RebuildCurve,
    AxisScale,
    RotationalScale,
    BreakJoin,
    EditSubdiv,
    MeshCurves,
    PlaceTool,
    FilletFlange,
    TubeFlange,
    PanelGap,
    VariableSurfaceOffset,
    ShellStitch,
    SetPlanar,
}

impl PartFeatureKind {
    /// Complete ordered catalog of all Part feature, Datum, and Surfacing constructor variants.
    pub const ALL: &'static [Self] = &[
        Self::Extrude,
        Self::Revolve,
        Self::Sweep,
        Self::Loft,
        Self::Fillet,
        Self::Chamfer,
        Self::Draft,
        Self::Hole,
        Self::Shell,
        Self::ThickenOffset,
        Self::Combine,
        Self::Split,
        Self::DirectEdit,
        Self::DeleteFace,
        Self::ReplaceFace,
        Self::Sculpt,
        Self::MoveBody,
        Self::DeleteBody,
        Self::RectangularPattern,
        Self::CircularPattern,
        Self::Mirror,
        Self::WorkPlaneOffset,
        Self::WorkPlaneParallelThroughPoint,
        Self::WorkPlaneThroughThreePoints,
        Self::WorkPlaneLineThroughPoint,
        Self::WorkPlaneNormalToAxis,
        Self::WorkPlaneAtAngleAboutAxis,
        Self::WorkPlaneThroughTwoAxes,
        Self::WorkAxisLine,
        Self::WorkAxisThroughPoints,
        Self::WorkPointCoordinates,
        Self::WorkPointAtReference,
        Self::WorkPlaneMidplane,
        Self::WorkPlaneTangent,
        Self::WorkPlaneTwoEdges,
        Self::WorkPlaneNormalToEdge,
        Self::WorkAxisFromGeometry,
        Self::WorkPointIntersection,
        Self::BoundaryPatch,
        Self::RuledSurface,
        Self::NetworkSurface,
        Self::FillSurface,
        Self::FitSurface,
        Self::BridgeSurface,
        Self::SurfaceOffset,
        Self::SurfaceFillet,
        Self::Trim,
        Self::Extend,
        Self::AlignSurface,
        Self::RebuildSurface,
        Self::FairSurface,
        Self::CvCurve,
        Self::EditPointCurve,
        Self::BlendCurve,
        Self::CvSculpt,
        Self::Deform,
        Self::FreeformBox,
        Self::FreeformPlane,
        Self::FreeformQuadBall,
        Self::ConvertToBaseFeature,
        Self::Mesh,
        Self::Stitch,
        Self::Coil,
        Self::Emboss,
        Self::Rib,
        Self::Unwrap,
        Self::Thread,
        Self::Slot,
        Self::Finish,
        Self::Mark,
        Self::BendPart,
        Self::SketchDrivenPattern,
        Self::Ucs,
        Self::IMate,
        Self::Simplify,
        Self::RepairBodies,
        Self::FitMeshFace,
        Self::CopyObject,
        Self::DerivedPart,
        Self::FreeformCylinder,
        Self::FreeformSphere,
        Self::FreeformTorus,
        Self::RailSurface,
        Self::SquareSurface,
        Self::RevolvedSurface,
        Self::SurfacePrimitive,
        Self::EditCurve,
        Self::KeypointCurve,
        Self::UntrimSurface,
        Self::EditMesh,
        Self::FreeformFace,
        Self::FreeformConvert,
        Self::Decal,
        Self::PlanarizeCurve,
        Self::ProjectCurve,
        Self::CurveFillet,
        Self::SubdivRevolve,
        Self::Detach,
        Self::FreeformThicken,
        Self::FreeformBridge,
        Self::FreeformMirror,
        Self::FreeformInsertEdge,
        Self::FreeformSubdivide,
        Self::FreeformWeldVertices,
        Self::FreeformMakeUniform,
        Self::Attach,
        Self::WorkPlaneFromGeometry,
        Self::WorkPointFromGeometry,
        Self::ContourSections,
        Self::CurveOnSurface,
        Self::SymmetricFillet,
        Self::ReverseSurfaceUv,
        Self::SymmetryPlaneAlign,
        Self::ZeroTransforms,
        Self::ObjectCopy,
        Self::ObjectMirror,
        Self::RebuildCurve,
        Self::AxisScale,
        Self::RotationalScale,
        Self::BreakJoin,
        Self::EditSubdiv,
        Self::MeshCurves,
        Self::PlaceTool,
        Self::FilletFlange,
        Self::TubeFlange,
        Self::PanelGap,
        Self::VariableSurfaceOffset,
        Self::ShellStitch,
        Self::SetPlanar,
    ];

    /// Resolve the canonical command ID (e.g. `"Create.Extrude"`, `"WorkPlane.Offset"`).
    pub const fn command_id(self) -> &'static str {
        spec_for(self).meta.command_id
    }

    /// Resolve the canonical display label (e.g. `"Extrude"`, `"Loft"`).
    pub const fn label(self) -> &'static str {
        spec_for(self).meta.label
    }

    /// Resolve the primary Command Bar alias (e.g. `"E"`, `"R"`, `"SW"`, `"LOFT"`).
    pub const fn alias(self) -> &'static str {
        spec_for(self).meta.alias
    }

    /// Resolve the canonical `features.add` / `features.list` wire kind string.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::PartFeatureKind;
    /// assert_eq!(PartFeatureKind::BoundaryPatch.wire_kind(), "boundaryPatch");
    /// ```
    pub const fn wire_kind(self) -> &'static str {
        wire_kinds::wire_kind_for(self)
    }

    /// Return `true` when `self` is a datum or body-delete slice rather than a `features.add` kind.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::PartFeatureKind;
    /// assert!(PartFeatureKind::WorkPlaneOffset.is_datum());
    /// assert!(!PartFeatureKind::BoundaryPatch.is_datum());
    /// ```
    pub const fn is_datum(self) -> bool {
        self.is_work_plane()
            || matches!(
                self,
                Self::DeleteBody
                    | Self::WorkAxisLine
                    | Self::WorkAxisThroughPoints
                    | Self::WorkAxisFromGeometry
                    | Self::WorkPointCoordinates
                    | Self::WorkPointAtReference
                    | Self::WorkPointIntersection
                    | Self::WorkPointFromGeometry
            )
    }

    const fn is_work_plane(self) -> bool {
        matches!(
            self,
            Self::WorkPlaneOffset
                | Self::WorkPlaneParallelThroughPoint
                | Self::WorkPlaneThroughThreePoints
                | Self::WorkPlaneLineThroughPoint
                | Self::WorkPlaneNormalToAxis
                | Self::WorkPlaneAtAngleAboutAxis
                | Self::WorkPlaneThroughTwoAxes
                | Self::WorkPlaneMidplane
                | Self::WorkPlaneTangent
                | Self::WorkPlaneTwoEdges
                | Self::WorkPlaneNormalToEdge
                | Self::WorkPlaneFromGeometry
        )
    }

    /// Map a concrete [`PartFeatureDefinition`] to its owning [`PartFeatureKind`], when covered.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::{PartFeatureDefinition, PartFeatureKind};
    /// fn classify(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    ///     PartFeatureKind::from_definition(def)
    /// }
    /// ```
    pub fn from_definition(def: &PartFeatureDefinition) -> Option<Self> {
        solid_kind_from_def(def)
            .or_else(|| datum_kind_from_def(def))
            .or_else(|| surfacing_slices::surfacing_kind_from_def(def))
    }
}
