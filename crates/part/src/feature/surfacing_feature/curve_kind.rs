// SPDX-License-Identifier: GPL-2.0-only
//! The kinds of a curve that a surfacing feature makes.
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
    TrimmedCurve,
    SectionCurve,
    ProjectedCurve,
    /// The curve in space of two views.
    CombinedCurve,
    TangentLine,
    ExtendedCurve,
    StretchedCurve,
    DuplicateCurve,
    FittedCurve,
    /// A profile that a transform put on two rails.
    RailedCurve,
    ProjectedTangent,
    BrokenCurve,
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
            Self::TrimmedCurve => "TrimmedCurve",
            Self::SectionCurve => "SectionCurve",
            Self::ProjectedCurve => "ProjectedCurve",
            Self::CombinedCurve => "CombinedCurve",
            Self::TangentLine => "TangentLine",
            Self::ExtendedCurve => "ExtendedCurve",
            Self::StretchedCurve => "StretchedCurve",
            Self::DuplicateCurve => "DuplicateCurve",
            Self::FittedCurve => "FittedCurve",
            Self::RailedCurve => "TransformedCurve",
            Self::ProjectedTangent => "ProjectedTangent",
            Self::BrokenCurve => "BrokenCurve",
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
            Self::TrimmedCurve => "Trimmed Curve",
            Self::SectionCurve => "Section Curve",
            Self::ProjectedCurve => "Projected Curve",
            Self::CombinedCurve => "Combined Curve",
            Self::TangentLine => "Tangent Line",
            Self::ExtendedCurve => "Extended Curve",
            Self::StretchedCurve => "Stretched Curve",
            Self::DuplicateCurve => "Duplicate Curve",
            Self::FittedCurve => "Fitted Curve",
            Self::RailedCurve => "Transformed Curve",
            Self::ProjectedTangent => "Projected Tangent",
            Self::BrokenCurve => "Broken Curve",
        }
    }
}
