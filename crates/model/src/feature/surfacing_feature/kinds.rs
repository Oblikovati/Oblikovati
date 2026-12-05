// SPDX-License-Identifier: GPL-2.0-only
//! Typed operation kind enums for first-class `Curve3D`, `DeformSurface`, and `MeshSurface`
//! surfacing features (#4250, #4258, #4259, #4261).

use serde::{Deserialize, Serialize};

/// Curve authoring / editing tool kind stored on `SurfacingOperation::Curve3D`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfacingCurveKind {
    CvCurve,
    EditPointCurve,
    BlendCurve,
    KeypointCurve,
    CurveFillet,
    ReverseCurve,
    RebuildCurve,
    FairCurve,
    PlanarizeCurve,
    OffsetCurve,
    SectionCurve,
}

impl SurfacingCurveKind {
    /// Default Model Browser feature name prefix for this curve kind.
    pub fn default_feature_prefix(self) -> &'static str {
        match self {
            Self::CvCurve => "CvCurve",
            Self::EditPointCurve => "EditPointCurve",
            Self::BlendCurve => "BlendCurve",
            Self::KeypointCurve => "KeypointCurve",
            Self::CurveFillet => "CurveFillet",
            Self::ReverseCurve => "ReverseCurve",
            Self::RebuildCurve => "RebuildCurve",
            Self::FairCurve => "FairCurve",
            Self::PlanarizeCurve => "PlanarizeCurve",
            Self::OffsetCurve => "OffsetCurve",
            Self::SectionCurve => "SectionCurve",
        }
    }

    /// Model Browser display kind label for this curve kind.
    pub fn browser_kind_name(self) -> &'static str {
        match self {
            Self::CvCurve => "CV Curve",
            Self::EditPointCurve => "Edit-Point Curve",
            Self::BlendCurve => "Blend Curve",
            Self::KeypointCurve => "Keypoint Curve",
            Self::CurveFillet => "Curve Fillet",
            Self::ReverseCurve => "Reverse Curve",
            Self::RebuildCurve => "Rebuild Curve",
            Self::FairCurve => "Fair Curve",
            Self::PlanarizeCurve => "Planarize Curve",
            Self::OffsetCurve => "Offset Curve",
            Self::SectionCurve => "Section Curve",
        }
    }
}

/// Deformation tool kind stored on `SurfacingOperation::DeformSurface`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfacingDeformKind {
    LatticeFfd,
    Bend,
    Twist,
    Taper,
    Stretch,
}

impl SurfacingDeformKind {
    /// Default Model Browser feature name prefix for this deform kind.
    pub fn default_feature_prefix(self) -> &'static str {
        match self {
            Self::LatticeFfd => "LatticeFfd",
            Self::Bend => "BendDeform",
            Self::Twist => "TwistDeform",
            Self::Taper => "TaperDeform",
            Self::Stretch => "StretchDeform",
        }
    }

    /// Model Browser display kind label for this deform kind.
    pub fn browser_kind_name(self) -> &'static str {
        match self {
            Self::LatticeFfd => "Lattice FFD",
            Self::Bend => "Bend Deform",
            Self::Twist => "Twist Deform",
            Self::Taper => "Taper Deform",
            Self::Stretch => "Stretch Deform",
        }
    }
}

/// Mesh processing / reverse-engineering tool kind stored on `SurfacingOperation::MeshSurface`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfacingMeshKind {
    NurbsToMesh,
    MeshSmooth,
    MeshReduce,
    MeshHoleFill,
    MeshOffset,
    FitNurbsFromMesh,
}

impl SurfacingMeshKind {
    /// Default Model Browser feature name prefix for this mesh kind.
    pub fn default_feature_prefix(self) -> &'static str {
        match self {
            Self::NurbsToMesh => "NurbsToMesh",
            Self::MeshSmooth => "MeshSmooth",
            Self::MeshReduce => "MeshReduce",
            Self::MeshHoleFill => "MeshHoleFill",
            Self::MeshOffset => "MeshOffset",
            Self::FitNurbsFromMesh => "FitNurbsFromMesh",
        }
    }

    /// Model Browser display kind label for this mesh kind.
    pub fn browser_kind_name(self) -> &'static str {
        match self {
            Self::NurbsToMesh => "NURBS to Mesh",
            Self::MeshSmooth => "Mesh Smooth",
            Self::MeshReduce => "Mesh Reduce",
            Self::MeshHoleFill => "Mesh Hole Fill",
            Self::MeshOffset => "Mesh Offset",
            Self::FitNurbsFromMesh => "Fit NURBS from Mesh",
        }
    }
}
