// SPDX-License-Identifier: GPL-2.0-only
//! Advanced Surfacing GUI pick-filter presets, workspace state, and shell actions (M49, #4248).

#[path = "surfacing_diagnostics.rs"]
mod diagnostics;
pub use diagnostics::{DiagnosticShaderParams, GuiDiagnosticShaderMode, GuiDiagnosticShaderPreset};
#[path = "surfacing_tool_dialog.rs"]
pub(crate) mod tool_dialog;
pub use tool_dialog::GuiSurfacePrimitiveKind;

use crate::GuiCommandState;

/// Surface & NURBS pick-filter preset exposed on the Advanced Surfaces > Select panel (#4248).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GuiSurfacePickFilter {
    #[default]
    All,
    Curve,
    Surface,
    Cv,
    Hull,
    TrimEdge,
    Construction,
}

impl GuiSurfacePickFilter {
    /// Ordered P0 surface/NURBS pick-filter presets for ribbon controls.
    pub const ALL: [Self; 7] = [
        Self::All,
        Self::Curve,
        Self::Surface,
        Self::Cv,
        Self::Hull,
        Self::TrimEdge,
        Self::Construction,
    ];

    /// Visible ribbon label matching `RIBBON-DESIGN.md` / `ribbon-map.json`.
    /// Example: `GuiSurfacePickFilter::Cv.label() == "CV"`.
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Select",
            Self::Curve => "Curve",
            Self::Surface => "Surface",
            Self::Cv => "CV",
            Self::Hull => "Hull",
            Self::TrimEdge => "Trim Edge",
            Self::Construction => "Construction",
        }
    }

    /// Canonical command ID matching `crates/automation/src/ribbon/ribbon_advanced_surfacing.rs`.
    pub fn command_id(self) -> &'static str {
        match self {
            Self::All => "Surfacing.PickObject",
            Self::Curve => "Surfacing.PickCurve",
            Self::Surface => "Surfacing.PickSurface",
            Self::Cv => "Surfacing.PickCv",
            Self::Hull => "Surfacing.PickHull",
            Self::TrimEdge => "Surfacing.PickTrimEdge",
            Self::Construction => "Surfacing.PickConstruction",
        }
    }
}

/// Construction plane creation mode reachable from Advanced Surfaces > Construction (#4248).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GuiConstructionPlaneMode {
    #[default]
    World,
    View,
    Slice,
    ThreePoint,
    Geom,
}

impl GuiConstructionPlaneMode {
    /// All supported construction plane creation modes.
    pub const ALL: [Self; 5] = [
        Self::World,
        Self::View,
        Self::Slice,
        Self::ThreePoint,
        Self::Geom,
    ];

    /// Visible ribbon label for this construction plane mode.
    pub fn label(self) -> &'static str {
        match self {
            Self::World => "World Plane",
            Self::View => "View Plane",
            Self::Slice => "Slice Plane",
            Self::ThreePoint => "3-Point Plane",
            Self::Geom => "Geom Plane",
        }
    }
}

/// Symmetry plane alignment target for Advanced Surfaces > Symmetry (#4249).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum GuiSymmetryPlanePreset {
    #[default]
    Xz,
    Yz,
    Xy,
    ActiveConstructionPlane,
}

impl GuiSymmetryPlanePreset {
    /// Visible ribbon label for this symmetry plane preset.
    pub fn label(self) -> &'static str {
        match self {
            Self::Xz => "XZ Plane",
            Self::Yz => "YZ Plane",
            Self::Xy => "XY Plane",
            Self::ActiveConstructionPlane => "Align to C-Plane",
        }
    }
}

/// Interactive Class-A surfacing tool on the active Part document (#4250-#4254, #4257-#4259).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum GuiSurfacingToolKind {
    // Surface
    Skin,
    Rail,
    Square,
    SurfaceRevolve,
    SurfacePrimitive,
    // Blend & Fillet
    SurfaceFillet,
    // Surface Edit
    TrimSurface,
    UntrimSurface,
    ExtendSurface,
    AlignSurface,
    RebuildSurface,
    FairSurface,
    // Subdivision
    SubdSurface,
    // Curve
    CvCurve,
    EditPointCurve,
    BlendCurve,
    KeypointCurve,
    CurveFillet,
    // Curve Edit
    ReverseCurve,
    RebuildCurve,
    FairCurve,
    PlanarizeCurve,
    ProjectCos,
    OffsetCurve,
    // Deform
    LatticeFfd,
    BendDeform,
    TwistDeform,
    TaperDeform,
    StretchDeform,
    // Mesh
    MeshSmooth,
    MeshReduce,
    MeshHoleFill,
    MeshOffset,
    FitNurbsFromMesh,
}

impl GuiSurfacingToolKind {
    /// All interactive Class-A surfacing tools exposed on the Advanced Surfaces ribbon.
    pub const ALL: [Self; 34] = [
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
        Self::LatticeFfd,
        Self::BendDeform,
        Self::TwistDeform,
        Self::TaperDeform,
        Self::StretchDeform,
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
            Self::LatticeFfd => "Lattice FFD",
            Self::BendDeform => "Bend",
            Self::TwistDeform => "Twist",
            Self::TaperDeform => "Taper",
            Self::StretchDeform => "Stretch",
            Self::MeshSmooth => "Mesh Smooth",
            Self::MeshReduce => "Mesh Reduce",
            Self::MeshHoleFill => "Hole Fill",
            Self::MeshOffset => "Mesh Offset",
            Self::FitNurbsFromMesh => "Fit NURBS from Mesh",
        }
    }
}

/// Snapshot of Advanced Surfacing workspace, P0 foundation, and Studio shell state on `GuiCommandState`.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiAdvancedSurfacingState {
    /// Exposes the `Advanced Surfaces` ribbon tab on Part documents (enabled by default; G1, #4248).
    pub workspace_enabled: bool,
    /// Active surface/NURBS pick filter mode.
    pub pick_filter: GuiSurfacePickFilter,
    /// Name of the active construction plane (`cplane#1`), if any.
    pub active_construction_plane: Option<String>,
    /// Active typed diagnostic shader mode, if any (#4255, #4260).
    pub active_diagnostic_shader: Option<GuiDiagnosticShaderMode>,
    /// Calibrated diagnostic shading parameters wired into `ViewportDiagnosticShader` (#4255, #4261).
    pub diagnostic_shader_params: DiagnosticShaderParams,
    /// Whether layer symmetry visualization/modeling is active (#4249, #4260).
    pub symmetry_active: bool,
    /// Whether live symmetry ghost display is temporarily suspended (#4249).
    pub symmetry_display_suspended: bool,
    /// Label of the active symmetry plane (e.g. `"XZ plane"`).
    pub symmetry_plane_name: Option<String>,
    /// Number of realized symmetric geometry creations in the current session.
    pub symmetric_geometry_count: usize,
    /// Whether NURBS control vertices (CVs) are displayed (#4260).
    pub show_cvs: bool,
    /// Whether NURBS control hulls are displayed (#4260).
    pub show_hulls: bool,
    /// Number of Studio display layers registered on the active document (#4260).
    pub layer_count: usize,
    /// Active transform pivot origin in database units (`cm`).
    pub active_pivot_origin: [f64; 3],
    /// Currently active interactive Class-A surfacing tool, if any.
    pub active_surfacing_tool: Option<GuiSurfacingToolKind>,
    /// Editable scalar parameters of the active surfacing tool session.
    pub active_tool_params: std::collections::BTreeMap<String, f64>,
}

impl Default for GuiAdvancedSurfacingState {
    fn default() -> Self {
        Self {
            workspace_enabled: true,
            pick_filter: GuiSurfacePickFilter::default(),
            active_construction_plane: None,
            active_diagnostic_shader: None,
            diagnostic_shader_params: DiagnosticShaderParams::default(),
            symmetry_active: false,
            symmetry_display_suspended: false,
            symmetry_plane_name: None,
            symmetric_geometry_count: 0,
            show_cvs: false,
            show_hulls: false,
            layer_count: 0,
            active_pivot_origin: [0.0; 3],
            active_surfacing_tool: None,
            active_tool_params: std::collections::BTreeMap::new(),
        }
    }
}

/// Shell actions dispatched by the Advanced Surfaces and Inspect > Analysis ribbon controls.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiAdvancedSurfacingAction {
    SetWorkspaceEnabled(bool),
    SetPickFilter(GuiSurfacePickFilter),
    ClearSelection,
    CreateConstructionPlane(GuiConstructionPlaneMode),
    ToggleConstructionPlane,
    PromoteConstructionPlane,
    CreateSkin,
    CreateRail,
    CreateSquare,
    CreateSurfaceRevolve,
    CreateSurfacePrimitive,
    CreateSurfacePrimitiveKind(GuiSurfacePrimitiveKind),
    CreateSurfaceFillet,
    CreateTrimSurface,
    CreateUntrimSurface,
    CreateExtendSurface,
    CreateAlignSurface,
    CreateRebuildSurface,
    CreateFairSurface,
    CreateSubdSurface,
    CreateCvCurve,
    CreateEditPointCurve,
    CreateBlendCurve,
    CreateKeypointCurve,
    CreateCurveFillet,
    ReverseCurve,
    RebuildCurve,
    FairCurve,
    PlanarizeCurve,
    ProjectCos,
    OffsetCurve,
    DeformLatticeFfd,
    DeformBend,
    DeformTwist,
    DeformTaper,
    DeformStretch,
    MeshSmooth,
    MeshReduce,
    MeshHoleFill,
    MeshOffset,
    FitNurbsFromMesh,
    SetSurfacingToolParam { key: String, value: f64 },
    AcceptSurfacingTool,
    CancelSurfacingTool,
    CenterPivot,
    ToggleSymmetry,
    ToggleSuspendSymmetryDisplay,
    SetSymmetryPlane(GuiSymmetryPlanePreset),
    CreateSymmetricGeometry,
    ToggleCvDisplay,
    ToggleHullDisplay,
    SetDiagnosticShader(Option<GuiDiagnosticShaderMode>),
    SetDiagnosticShaderParams(DiagnosticShaderParams),
    ApplyDiagnosticShaderPreset(GuiDiagnosticShaderPreset),
}

impl GuiAdvancedSurfacingAction {
    /// Determine whether an Advanced Surfacing action is enabled for the active document.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        use oblikovati_api::types::DOCUMENT_PART;
        if matches!(self, Self::SetWorkspaceEnabled(_)) {
            return state.document.is_some() && state.document_type == Some(DOCUMENT_PART);
        }
        state.document.is_some()
            && !state.transaction_open
            && state.authoring != crate::GuiAuthoringContext::Sketch
            && state.document_type == Some(DOCUMENT_PART)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART};

    #[test]
    fn surface_pick_filter_presets_have_unique_labels_and_command_ids() {
        let mut labels = std::collections::BTreeSet::new();
        let mut ids = std::collections::BTreeSet::new();
        for preset in GuiSurfacePickFilter::ALL {
            assert!(labels.insert(preset.label()));
            assert!(ids.insert(preset.command_id()));
        }
        assert_eq!(labels.len(), 7);
    }

    #[test]
    fn diagnostic_shader_and_cplane_modes_have_unique_labels() {
        let shader_labels: std::collections::BTreeSet<&str> = GuiDiagnosticShaderMode::ALL
            .into_iter()
            .map(GuiDiagnosticShaderMode::label)
            .collect();
        assert_eq!(shader_labels.len(), 11);

        let plane_labels: std::collections::BTreeSet<&str> = GuiConstructionPlaneMode::ALL
            .into_iter()
            .map(GuiConstructionPlaneMode::label)
            .collect();
        assert_eq!(plane_labels.len(), 5);
    }

    #[test]
    fn surfacing_actions_are_enabled_only_on_idle_part_documents() {
        let mut state = GuiCommandState::default();
        let action = GuiAdvancedSurfacingAction::SetPickFilter(GuiSurfacePickFilter::Cv);
        assert!(!action.enabled(&state));

        state.document = Some(1);
        state.document_type = Some(DOCUMENT_ASSEMBLY);
        assert!(!action.enabled(&state));

        state.document_type = Some(DOCUMENT_PART);
        assert!(action.enabled(&state));

        state.authoring = crate::GuiAuthoringContext::Sketch;
        assert!(!action.enabled(&state));
    }

    #[test]
    fn studio_shell_state_defaults_and_actions_enablement() {
        let defaults = GuiAdvancedSurfacingState::default();
        assert!(defaults.workspace_enabled);
        assert_eq!(defaults.pick_filter, GuiSurfacePickFilter::All);
        assert!(defaults.active_construction_plane.is_none());
        assert!(defaults.active_diagnostic_shader.is_none());
        assert_eq!(
            defaults.diagnostic_shader_params,
            DiagnosticShaderParams::default()
        );
        assert!(!defaults.symmetry_active);
        assert!(!defaults.symmetry_display_suspended);
        assert!(defaults.symmetry_plane_name.is_none());
        assert_eq!(defaults.symmetric_geometry_count, 0);
        assert!(!defaults.show_cvs);
        assert!(!defaults.show_hulls);
        assert_eq!(defaults.layer_count, 0);
        assert_eq!(defaults.active_pivot_origin, [0.0; 3]);
        assert!(defaults.active_surfacing_tool.is_none());

        let state = GuiCommandState {
            document: Some(1),
            document_type: Some(DOCUMENT_PART),
            ..Default::default()
        };
        for action in [
            GuiAdvancedSurfacingAction::ToggleSymmetry,
            GuiAdvancedSurfacingAction::ToggleSuspendSymmetryDisplay,
            GuiAdvancedSurfacingAction::SetSymmetryPlane(GuiSymmetryPlanePreset::Xz),
            GuiAdvancedSurfacingAction::CreateSymmetricGeometry,
            GuiAdvancedSurfacingAction::CreateConstructionPlane(GuiConstructionPlaneMode::View),
            GuiAdvancedSurfacingAction::ToggleCvDisplay,
            GuiAdvancedSurfacingAction::ToggleHullDisplay,
            GuiAdvancedSurfacingAction::SetDiagnosticShader(Some(GuiDiagnosticShaderMode::Zebra)),
            GuiAdvancedSurfacingAction::SetDiagnosticShader(None),
            GuiAdvancedSurfacingAction::SetDiagnosticShaderParams(DiagnosticShaderParams::default()),
            GuiAdvancedSurfacingAction::ApplyDiagnosticShaderPreset(
                GuiDiagnosticShaderPreset::FineZebra,
            ),
            GuiAdvancedSurfacingAction::CreateCvCurve,
            GuiAdvancedSurfacingAction::ReverseCurve,
            GuiAdvancedSurfacingAction::DeformLatticeFfd,
            GuiAdvancedSurfacingAction::MeshSmooth,
            GuiAdvancedSurfacingAction::FitNurbsFromMesh,
            GuiAdvancedSurfacingAction::AcceptSurfacingTool,
            GuiAdvancedSurfacingAction::CancelSurfacingTool,
        ] {
            assert!(action.enabled(&state));
        }
        let tool_labels: std::collections::BTreeSet<&str> = GuiSurfacingToolKind::ALL
            .into_iter()
            .map(GuiSurfacingToolKind::label)
            .collect();
        assert_eq!(tool_labels.len(), 34);
        assert!(defaults.active_tool_params.is_empty());
    }
}
