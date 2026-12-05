// SPDX-License-Identifier: GPL-2.0-only
//! Action-to-tool mapping, feature name allocation, and GUI/Model enum conversions
//! for `DesktopOwner` Advanced Surfacing (#4248, #4251, #4261).

use oblikovati_gui::{
    GuiAdvancedSurfacingAction, GuiDiagnosticShaderMode, GuiSurfacePickFilter,
    GuiSurfacingToolKind,
};
use oblikovati_model::{
    history::DocumentSnapshot, surfacing::diagnostics::DiagnosticShaderMode,
};

/// Map any tool-staging `GuiAdvancedSurfacingAction` to its `GuiSurfacingToolKind`.
pub(crate) fn tool_kind_for_action(
    action: &GuiAdvancedSurfacingAction,
) -> Option<GuiSurfacingToolKind> {
    use GuiAdvancedSurfacingAction as A;
    use GuiSurfacingToolKind as K;
    Some(match action {
        A::CreateSkin => K::Skin,
        A::CreateRail => K::Rail,
        A::CreateSquare => K::Square,
        A::CreateSurfaceRevolve => K::SurfaceRevolve,
        A::CreateSurfacePrimitive => K::SurfacePrimitive,
        A::CreateSurfaceFillet => K::SurfaceFillet,
        A::CreateTrimSurface => K::TrimSurface,
        A::CreateUntrimSurface => K::UntrimSurface,
        A::CreateExtendSurface => K::ExtendSurface,
        A::CreateAlignSurface => K::AlignSurface,
        A::CreateRebuildSurface => K::RebuildSurface,
        A::CreateFairSurface => K::FairSurface,
        A::CreateSubdSurface => K::SubdSurface,
        A::CreateCvCurve => K::CvCurve,
        A::CreateEditPointCurve => K::EditPointCurve,
        A::CreateBlendCurve => K::BlendCurve,
        A::CreateKeypointCurve => K::KeypointCurve,
        A::CreateCurveFillet => K::CurveFillet,
        A::ReverseCurve => K::ReverseCurve,
        A::RebuildCurve => K::RebuildCurve,
        A::FairCurve => K::FairCurve,
        A::PlanarizeCurve => K::PlanarizeCurve,
        A::ProjectCos => K::ProjectCos,
        A::OffsetCurve => K::OffsetCurve,
        A::StartEditCvs => K::EditCvs,
        A::DeformLatticeFfd => K::LatticeFfd,
        A::DeformBend => K::BendDeform,
        A::DeformTwist => K::TwistDeform,
        A::DeformTaper => K::TaperDeform,
        A::DeformStretch => K::StretchDeform,
        A::NurbsToMesh => K::NurbsToMesh,
        A::MeshSmooth => K::MeshSmooth,
        A::MeshReduce => K::MeshReduce,
        A::MeshHoleFill => K::MeshHoleFill,
        A::MeshOffset => K::MeshOffset,
        A::FitNurbsFromMesh => K::FitNurbsFromMesh,
        _ => return None,
    })
}

/// Allocate the next unique browser name (`Skin1`, `SurfaceFillet1`, `Mirror1`, etc.).
pub(crate) fn next_surfacing_feature_name(snapshot: &DocumentSnapshot, prefix: &str) -> String {
    for idx in 1usize.. {
        let candidate = format!("{prefix}{idx}");
        let taken = snapshot
            .work_geometry
            .features()
            .iter()
            .any(|feature| feature.name() == candidate);
        if !taken {
            return candidate;
        }
    }
    format!("{prefix}1")
}

pub(crate) fn gui_to_model_shader_mode(mode: GuiDiagnosticShaderMode) -> DiagnosticShaderMode {
    match mode {
        GuiDiagnosticShaderMode::Zebra => DiagnosticShaderMode::Zebra,
        GuiDiagnosticShaderMode::HighlightLines => DiagnosticShaderMode::HighlightLines,
        GuiDiagnosticShaderMode::LightTunnel => DiagnosticShaderMode::LightTunnel,
        GuiDiagnosticShaderMode::Isophote => DiagnosticShaderMode::Isophote,
        GuiDiagnosticShaderMode::GaussianCurvature => DiagnosticShaderMode::GaussianCurvature,
        GuiDiagnosticShaderMode::MeanCurvature => DiagnosticShaderMode::MeanCurvature,
        GuiDiagnosticShaderMode::MinCurvature => DiagnosticShaderMode::MinCurvature,
        GuiDiagnosticShaderMode::MaxCurvature => DiagnosticShaderMode::MaxCurvature,
        GuiDiagnosticShaderMode::DraftAngle => DiagnosticShaderMode::DraftAngle,
        GuiDiagnosticShaderMode::Orientation => DiagnosticShaderMode::Orientation,
        GuiDiagnosticShaderMode::ClayAo => DiagnosticShaderMode::ClayAo,
    }
}

pub(crate) fn model_to_gui_shader_mode(mode: DiagnosticShaderMode) -> GuiDiagnosticShaderMode {
    match mode {
        DiagnosticShaderMode::Zebra => GuiDiagnosticShaderMode::Zebra,
        DiagnosticShaderMode::HighlightLines => GuiDiagnosticShaderMode::HighlightLines,
        DiagnosticShaderMode::LightTunnel => GuiDiagnosticShaderMode::LightTunnel,
        DiagnosticShaderMode::Isophote => GuiDiagnosticShaderMode::Isophote,
        DiagnosticShaderMode::GaussianCurvature => GuiDiagnosticShaderMode::GaussianCurvature,
        DiagnosticShaderMode::MeanCurvature => GuiDiagnosticShaderMode::MeanCurvature,
        DiagnosticShaderMode::MinCurvature => GuiDiagnosticShaderMode::MinCurvature,
        DiagnosticShaderMode::MaxCurvature => GuiDiagnosticShaderMode::MaxCurvature,
        DiagnosticShaderMode::DraftAngle => GuiDiagnosticShaderMode::DraftAngle,
        DiagnosticShaderMode::Orientation => GuiDiagnosticShaderMode::Orientation,
        DiagnosticShaderMode::ClayAo => GuiDiagnosticShaderMode::ClayAo,
    }
}

pub(crate) fn session_surface_pick_filter(
    mode: GuiSurfacePickFilter,
) -> oblikovati_session::selection::SurfacePickFilter {
    use GuiSurfacePickFilter as Gui;
    use oblikovati_session::selection::SurfacePickFilter as Session;
    match mode {
        Gui::All => Session::All,
        Gui::Curve => Session::Curve,
        Gui::Surface => Session::Surface,
        Gui::Cv => Session::Cv,
        Gui::Hull => Session::Hull,
        Gui::TrimEdge => Session::TrimEdge,
        Gui::Construction => Session::Construction,
    }
}

pub(crate) fn gui_surface_pick_filter(
    filter: &oblikovati_session::selection::SurfacePickFilter,
) -> GuiSurfacePickFilter {
    use GuiSurfacePickFilter as Gui;
    use oblikovati_session::selection::SurfacePickFilter as Session;
    match filter {
        Session::All | Session::Custom(_) => Gui::All,
        Session::Curve => Gui::Curve,
        Session::Surface => Gui::Surface,
        Session::Cv => Gui::Cv,
        Session::Hull => Gui::Hull,
        Session::TrimEdge => Gui::TrimEdge,
        Session::Construction => Gui::Construction,
    }
}
