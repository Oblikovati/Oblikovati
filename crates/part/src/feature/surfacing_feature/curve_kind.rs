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

/// Each kind, the start of the name of its feature, and its name in the Model Browser.
const NAMES: [(SurfacingCurveKind, &str, &str); 22] = {
    use SurfacingCurveKind as Kind;
    [
        (Kind::CvCurve, "CvCurve", "CV Curve"),
        (Kind::EditPointCurve, "EditPointCurve", "Edit-Point Curve"),
        (Kind::BlendCurve, "BlendCurve", "Blend Curve"),
        (Kind::KeypointCurve, "KeypointCurve", "Keypoint Curve"),
        (Kind::CurveFillet, "CurveFillet", "Curve Fillet"),
        (Kind::ReverseCurve, "ReverseCurve", "Reverse Curve"),
        (Kind::RebuildCurve, "RebuildCurve", "Rebuild Curve"),
        (Kind::FairCurve, "FairCurve", "Fair Curve"),
        (Kind::PlanarizeCurve, "PlanarizeCurve", "Planarize Curve"),
        (Kind::OffsetCurve, "OffsetCurve", "Offset Curve"),
        (Kind::TrimmedCurve, "TrimmedCurve", "Trimmed Curve"),
        (Kind::SectionCurve, "SectionCurve", "Section Curve"),
        (Kind::ProjectedCurve, "ProjectedCurve", "Projected Curve"),
        (Kind::CombinedCurve, "CombinedCurve", "Combined Curve"),
        (Kind::TangentLine, "TangentLine", "Tangent Line"),
        (Kind::ExtendedCurve, "ExtendedCurve", "Extended Curve"),
        (Kind::StretchedCurve, "StretchedCurve", "Stretched Curve"),
        (Kind::DuplicateCurve, "DuplicateCurve", "Duplicate Curve"),
        (Kind::FittedCurve, "FittedCurve", "Fitted Curve"),
        (Kind::RailedCurve, "TransformedCurve", "Transformed Curve"),
        (
            Kind::ProjectedTangent,
            "ProjectedTangent",
            "Projected Tangent",
        ),
        (Kind::BrokenCurve, "BrokenCurve", "Broken Curve"),
    ]
};

impl SurfacingCurveKind {
    /// Default Model Browser feature name prefix for this curve kind.
    pub fn default_feature_prefix(self) -> &'static str {
        self.names()[0]
    }

    /// Model Browser display kind label for this curve kind.
    pub fn browser_kind_name(self) -> &'static str {
        self.names()[1]
    }

    fn names(self) -> [&'static str; 2] {
        let own = NAMES.iter().find(|(kind, ..)| *kind == self);
        own.map_or(["Curve"; 2], |(_, prefix, name)| [*prefix, *name])
    }
}

#[cfg(test)]
#[path = "curve_kind_tests.rs"]
mod tests;
