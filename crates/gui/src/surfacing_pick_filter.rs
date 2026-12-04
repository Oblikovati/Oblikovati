// SPDX-License-Identifier: GPL-2.0-only
//! Advanced Surfacing GUI pick-filter presets, workspace state, and shell actions (M49, #4248).

#[path = "surfacing_diagnostics.rs"]
mod diagnostics;
pub use diagnostics::{DiagnosticShaderParams, GuiDiagnosticShaderMode, GuiDiagnosticShaderPreset};
#[path = "surfacing_tool_dialog.rs"]
pub(crate) mod tool_dialog;
pub use tool_dialog::{
    GuiSurfacePrimitiveKind, SurfacingOptionField, SurfacingOptionWidget,
    command_prompt as surfacing_tool_command_prompt, tool_option_field_labels,
    tool_option_field_labels_for_params, tool_option_fields, tool_option_fields_for_params,
    tool_option_schema, tool_requires_picks, window_title as surfacing_tool_window_title,
};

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
    NurbsToMesh,
    MeshSmooth,
    MeshReduce,
    MeshHoleFill,
    MeshOffset,
    FitNurbsFromMesh,
}

impl GuiSurfacingToolKind {
    /// All interactive Class-A surfacing tools exposed on the Advanced Surfaces ribbon.
    pub const ALL: [Self; 35] = [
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

    /// Floating option-window title exposed by the surfacing tool dialog.
    pub fn option_window_title(self) -> &'static str {
        tool_dialog::window_title(self)
    }

    /// Interactive command prompt exposed by the surfacing tool dialog and status bar.
    pub fn command_prompt(self) -> &'static str {
        tool_dialog::command_prompt(self)
    }
}

#[path = "surfacing_control_panel.rs"]
pub(crate) mod control_panel;
pub use crate::ribbon_advanced_surfacing::advanced_surfacing_ribbon_panels;
pub use control_panel::{
    DEFAULT_ISOPARM_DISPLAY_SPANS, GuiActiveSurfaceInfo, MAX_ISOPARM_DISPLAY_SPANS,
    MIN_ISOPARM_DISPLAY_SPANS, clamp_isoparm_display_spans,
};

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
    /// Whether the Symmetric Modeling Options window is open (#4249).
    pub symmetry_options_open: bool,
    /// Whether the transform pivot viewport marker is visible (#4249).
    pub show_pivot_marker: bool,
    /// Whether local transform axes are active (#4249).
    pub local_axes_active: bool,
    /// Number of realized symmetric geometry creations in the current session.
    pub symmetric_geometry_count: usize,
    /// Whether green U/V isoparm wireframes are displayed on surfacing bodies (#4260).
    pub show_isoparms: bool,
    /// Number of interior U/V isoparm spans per surface patch (1..=16, default 4; #4260).
    pub isoparm_display_spans: u8,
    /// Whether NURBS control vertices (CVs) are displayed (#4260).
    pub show_cvs: bool,
    /// Whether NURBS control hulls are displayed (#4260).
    pub show_hulls: bool,
    /// Whether the dockable Surfacing Control Panel is open (#4255, #4260).
    pub control_panel_open: bool,
    /// Degree/span summary of the active surfacing feature for the Control Panel.
    pub active_surface_info: Option<GuiActiveSurfaceInfo>,
    /// Number of Studio display layers registered on the active document (#4260).
    pub layer_count: usize,
    /// Active transform pivot origin in database units (`cm`).
    pub active_pivot_origin: [f64; 3],
    /// Currently active interactive Class-A surfacing tool, if any.
    pub active_surfacing_tool: Option<GuiSurfacingToolKind>,
    /// Editable scalar parameters of the active surfacing tool session.
    pub active_tool_params: std::collections::BTreeMap<String, f64>,
    /// Whether the active surfacing tool session requires picked document inputs before Accept.
    pub active_tool_pick_mode: bool,
    /// Display labels of currently picked document geometry inputs on the active tool session.
    pub active_tool_picked_labels: Vec<String>,
    /// Minimum number of picked inputs required by the active tool when in pick mode.
    pub active_tool_required_picks: usize,
    /// Optional maximum number of picked inputs allowed by the active tool (`None` = unlimited).
    pub active_tool_max_picks: Option<usize>,
    /// Human-readable description of the required picked inputs (e.g. `"section curves"`).
    pub active_tool_required_label: String,
    /// Whether Accept (Go) is currently allowed for the active surfacing tool session.
    pub active_tool_can_accept: bool,
    /// Available pick candidates `(id_key, display_label)` from existing sketches and surfaces.
    pub available_pick_candidates: Vec<(String, String)>,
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
            symmetry_options_open: false,
            show_pivot_marker: false,
            local_axes_active: false,
            symmetric_geometry_count: 0,
            show_isoparms: true,
            isoparm_display_spans: DEFAULT_ISOPARM_DISPLAY_SPANS,
            show_cvs: false,
            show_hulls: false,
            control_panel_open: false,
            active_surface_info: None,
            layer_count: 0,
            active_pivot_origin: [0.0; 3],
            active_surfacing_tool: None,
            active_tool_params: std::collections::BTreeMap::new(),
            active_tool_pick_mode: false,
            active_tool_picked_labels: Vec::new(),
            active_tool_required_picks: 0,
            active_tool_max_picks: None,
            active_tool_required_label: String::new(),
            active_tool_can_accept: true,
            available_pick_candidates: Vec::new(),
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
    CreateConstructionPoint,
    CreateConstructionVector,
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
    NurbsToMesh,
    MeshSmooth,
    MeshReduce,
    MeshHoleFill,
    MeshOffset,
    FitNurbsFromMesh,
    SetSurfacingToolParam { key: String, value: f64 },
    SetSurfacingPickMode(bool),
    AddSurfacingPickCandidate(String),
    ClearSurfacingPicks,
    AcceptSurfacingTool,
    CancelSurfacingTool,
    CenterPivot,
    SetPivot([f64; 3]),
    ToggleLocalAxes,
    ToggleSymmetry,
    SetSymmetryOptionsOpen(bool),
    ToggleSuspendSymmetryDisplay,
    SetSymmetryPlane(GuiSymmetryPlanePreset),
    CreateSymmetricGeometry,
    ToggleIsoparmDisplay,
    SetIsoparmDisplaySpans(u8),
    ToggleSurfacingControlPanel,
    SetSurfacingControlPanelOpen(bool),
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
        if matches!(
            self,
            Self::SetWorkspaceEnabled(_)
                | Self::SetSurfacingControlPanelOpen(false)
                | Self::SetSymmetryOptionsOpen(false)
        ) {
            return state.document.is_some() && state.document_type == Some(DOCUMENT_PART);
        }
        state.document.is_some()
            && !state.transaction_open
            && state.authoring != crate::GuiAuthoringContext::Sketch
            && state.document_type == Some(DOCUMENT_PART)
    }
}

#[cfg(test)]
#[path = "surfacing_pick_filter_tests.rs"]
mod tests;
