// SPDX-License-Identifier: GPL-2.0-only
//! Advanced Surfacing GUI pick-filter presets, workspace state, and shell actions (M49, #4248).

#[path = "surfacing_diagnostics.rs"]
mod diagnostics;
pub use diagnostics::{DiagnosticShaderParams, GuiDiagnosticShaderMode, GuiDiagnosticShaderPreset};
#[path = "surfacing_tool_kind.rs"]
mod tool_kind;
pub use tool_kind::GuiSurfacingToolKind;
#[path = "surfacing_tool_dialog.rs"]
pub(crate) mod tool_dialog;
pub use tool_dialog::{
    GuiSurfacePrimitiveKind, SurfacingFieldGroup, SurfacingOptionField, SurfacingOptionWidget,
    command_prompt as surfacing_tool_command_prompt, field_group as surfacing_field_group,
    tool_option_field_labels, tool_option_field_labels_for_params, tool_option_fields,
    tool_option_fields_for_params, tool_option_schema, tool_requires_picks,
    window_title as surfacing_tool_window_title,
};
#[path = "surfacing_viewport_bar.rs"]
pub(crate) mod viewport_bar;
pub use viewport_bar::viewport_display_bar_summary;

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
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiSurfacePickFilter;
    /// assert_eq!(GuiSurfacePickFilter::Cv.label(), "CV");
    /// ```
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
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiSurfacePickFilter;
    /// assert_eq!(GuiSurfacePickFilter::Cv.command_id(), "Surfacing.PickCv");
    /// ```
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
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiConstructionPlaneMode;
    /// assert_eq!(GuiConstructionPlaneMode::World.label(), "World Plane");
    /// ```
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
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiSymmetryPlanePreset;
    /// assert_eq!(GuiSymmetryPlanePreset::Xz.label(), "XZ Plane");
    /// ```
    pub fn label(self) -> &'static str {
        match self {
            Self::Xz => "XZ Plane",
            Self::Yz => "YZ Plane",
            Self::Xy => "XY Plane",
            Self::ActiveConstructionPlane => "Align to C-Plane",
        }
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
    /// Retained legacy workspace flag kept for host/test compatibility (#4248); surfacing
    /// pick filters and tools are always gated on active Part authoring context rather than
    /// this toggle.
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
    /// Whether live 3D curvature comb overlays are displayed on curves and surface boundaries (#4255).
    pub show_curvature_comb: bool,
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
    /// Parametric scalar expressions attached to parameters on the active tool session.
    pub active_tool_param_expressions: std::collections::BTreeMap<String, String>,
    /// Existing feature ID being edited in place when opened from Model Browser `Edit Feature`.
    pub active_tool_editing_feature: Option<oblikovati_foundation::DatumFeatureId>,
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
    /// Human-readable feedback for the most recent curve endpoint snap, if any (#4250, #4255).
    pub last_snap_label: Option<String>,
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
            show_curvature_comb: false,
            control_panel_open: false,
            active_surface_info: None,
            layer_count: 0,
            active_pivot_origin: [0.0; 3],
            active_surfacing_tool: None,
            active_tool_params: std::collections::BTreeMap::new(),
            active_tool_param_expressions: std::collections::BTreeMap::new(),
            active_tool_editing_feature: None,
            active_tool_pick_mode: false,
            active_tool_picked_labels: Vec::new(),
            active_tool_required_picks: 0,
            active_tool_max_picks: None,
            active_tool_required_label: String::new(),
            active_tool_can_accept: true,
            available_pick_candidates: Vec::new(),
            last_snap_label: None,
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
    StartEditCvs,
    CommitCvSculpt {
        u_index: usize,
        v_index: usize,
        delta_uvn: [f64; 3],
    },
    DragSelectedCv {
        delta_world: [f64; 3],
        axis_lock: Option<u8>,
    },
    EditSurfacingFeature(oblikovati_foundation::DatumFeatureId),
    SetSurfacingToolParam {
        key: String,
        value: f64,
    },
    SetSurfacingParamExpression {
        key: String,
        expression: String,
    },
    SetSurfacingPickMode(bool),
    AddSurfacingPickCandidate(String),
    AddCurvePointCoordinate {
        x: f64,
        y: f64,
        z: f64,
        relative: bool,
    },
    UndoLastCurvePoint,
    ClearSurfacingPicks,
    AcceptSurfacingTool,
    ApplyAndNewSurfacingTool,
    CancelSurfacingTool,
    ToggleBrowserLayerVisibility(u32),
    CycleBrowserLayerLock(u32),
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
    ToggleCurvatureComb,
    SetDiagnosticShader(Option<GuiDiagnosticShaderMode>),
    SetDiagnosticShaderParams(DiagnosticShaderParams),
    ApplyDiagnosticShaderPreset(GuiDiagnosticShaderPreset),
}

impl GuiAdvancedSurfacingAction {
    /// Determine whether an Advanced Surfacing action is enabled for the active document.
    ///
    /// Surfacing pick filters and tool actions depend directly on the active Part document
    /// and non-Sketch authoring context without legacy `workspace_enabled` gating (#4248).
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::DOCUMENT_PART;
    /// use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiCommandState, GuiSurfacePickFilter};
    /// let state = GuiCommandState {
    ///     document: Some(1),
    ///     document_type: Some(DOCUMENT_PART),
    ///     ..Default::default()
    /// };
    /// assert!(GuiAdvancedSurfacingAction::SetPickFilter(GuiSurfacePickFilter::Cv).enabled(&state));
    /// ```
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        use oblikovati_api::types::DOCUMENT_PART;
        if state.document.is_none() || state.document_type != Some(DOCUMENT_PART) {
            return false;
        }
        if matches!(
            self,
            Self::SetWorkspaceEnabled(_)
                | Self::SetSurfacingControlPanelOpen(false)
                | Self::SetSymmetryOptionsOpen(false)
        ) {
            return true;
        }
        !state.transaction_open && state.authoring != crate::GuiAuthoringContext::Sketch
    }
}

#[cfg(test)]
#[path = "surfacing_pick_filter_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "surfacing_unified_ux_tests.rs"]
mod unified_ux_tests;
