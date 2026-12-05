// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Class-A surfacing tool kinds for the unified Surface tab and Properties panel
//! (#4248-#4261).

use super::tool_dialog;

/// Interactive Class-A surfacing tool on the active Part document (#4250-#4254, #4257-#4259).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum GuiSurfacingToolKind {
    // Create
    Skin,
    Rail,
    Square,
    SurfaceRevolve,
    SurfacePrimitive,
    SubdSurface,
    // Blend & Fillet
    SurfaceFillet,
    // Modify
    TrimSurface,
    UntrimSurface,
    ExtendSurface,
    AlignSurface,
    RebuildSurface,
    FairSurface,
    // Curves
    CvCurve,
    EditPointCurve,
    BlendCurve,
    KeypointCurve,
    CurveFillet,
    ReverseCurve,
    RebuildCurve,
    FairCurve,
    PlanarizeCurve,
    ProjectCos,
    OffsetCurve,
    // Sculpt & Refine
    EditCvs,
    LatticeFfd,
    BendDeform,
    TwistDeform,
    TaperDeform,
    StretchDeform,
    NurbsToMesh,
    MeshSmooth,
    MeshReduce,
    MeshHoleFill,
    MeshOffset,
    FitNurbsFromMesh,
}

impl GuiSurfacingToolKind {
    /// All interactive Class-A surfacing tools exposed on the Surface ribbon.
    pub const ALL: [Self; 36] = [
        Self::Skin,
        Self::Rail,
        Self::Square,
        Self::SurfaceRevolve,
        Self::SurfacePrimitive,
        Self::SurfaceFillet,
        Self::TrimSurface,
        Self::UntrimSurface,
        Self::ExtendSurface,
        Self::AlignSurface,
        Self::RebuildSurface,
        Self::FairSurface,
        Self::SubdSurface,
        Self::CvCurve,
        Self::EditPointCurve,
        Self::BlendCurve,
        Self::KeypointCurve,
        Self::CurveFillet,
        Self::ReverseCurve,
        Self::RebuildCurve,
        Self::FairCurve,
        Self::PlanarizeCurve,
        Self::ProjectCos,
        Self::OffsetCurve,
        Self::EditCvs,
        Self::LatticeFfd,
        Self::BendDeform,
        Self::TwistDeform,
        Self::TaperDeform,
        Self::StretchDeform,
        Self::NurbsToMesh,
        Self::MeshSmooth,
        Self::MeshReduce,
        Self::MeshHoleFill,
        Self::MeshOffset,
        Self::FitNurbsFromMesh,
    ];

    /// Visible label for the interactive surfacing command.
    pub fn label(self) -> &'static str {
        match self {
            Self::Skin => "Skin",
            Self::Rail => "Rail",
            Self::Square => "Square",
            Self::SurfaceRevolve => "Revolve",
            Self::SurfacePrimitive => "Primitives",
            Self::SurfaceFillet => "Round / Fillet",
            Self::TrimSurface => "Trim",
            Self::UntrimSurface => "Untrim",
            Self::ExtendSurface => "Extend",
            Self::AlignSurface => "Align",
            Self::RebuildSurface => "Rebuild",
            Self::FairSurface => "Fair",
            Self::SubdSurface => "SubD",
            Self::CvCurve => "CV Curve",
            Self::EditPointCurve => "Edit-Point Curve",
            Self::BlendCurve => "Blend Curve",
            Self::KeypointCurve => "Keypoint Line/Arc/Circle",
            Self::CurveFillet => "Curve Fillet",
            Self::ReverseCurve => "Reverse",
            Self::RebuildCurve => "Rebuild Curve",
            Self::FairCurve => "Fair Curve",
            Self::PlanarizeCurve => "Planarize",
            Self::ProjectCos => "Project COS",
            Self::OffsetCurve => "Offset Curve",
            Self::EditCvs => "Edit CVs",
            Self::LatticeFfd => "Lattice FFD",
            Self::BendDeform => "Bend",
            Self::TwistDeform => "Twist",
            Self::TaperDeform => "Taper",
            Self::StretchDeform => "Stretch",
            Self::NurbsToMesh => "NURBS to Mesh",
            Self::MeshSmooth => "Mesh Smooth",
            Self::MeshReduce => "Mesh Reduce",
            Self::MeshHoleFill => "Hole Fill",
            Self::MeshOffset => "Mesh Offset",
            Self::FitNurbsFromMesh => "Fit NURBS from Mesh",
        }
    }

    /// Dockable Properties panel title exposed by the surfacing tool dialog.
    pub fn option_window_title(self) -> &'static str {
        tool_dialog::window_title(self)
    }

    /// Interactive command prompt exposed by the surfacing tool dialog and status bar.
    pub fn command_prompt(self) -> &'static str {
        tool_dialog::command_prompt(self)
    }
}
