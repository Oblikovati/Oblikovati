// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Class-A surfacing tool session state, parameter validation, and
//! Studio enum conversions for `DesktopOwner` (M49 Step 8A; #4251-#4254, #4257, #4261).

#[path = "owner_surfacing_builders.rs"]
mod builders;
#[path = "owner_surfacing_builders_ext.rs"]
mod builders_ext;
#[path = "owner_surfacing_pick_candidates.rs"]
mod pick_candidates;
#[path = "owner_surfacing_picks.rs"]
mod picks;

pub(super) use pick_candidates::{apply_pick_action, pick_ui_snapshot};
pub use picks::PickedSurfacingInput;

use oblikovati_gui::{
    DEFAULT_ISOPARM_DISPLAY_SPANS, DiagnosticShaderParams, GuiAdvancedSurfacingAction,
    GuiDiagnosticShaderMode, GuiSurfacePickFilter, GuiSurfacingToolKind,
};
use oblikovati_model::{
    feature::surfacing_feature::SurfacingFeatureDefinition,
    history::DocumentSnapshot,
    surfacing::{
        ObjectPivot, SymmetryLayerState, SymmetryPlane,
        diagnostics::DiagnosticShaderMode,
        studio::{DEFAULT_LAYER_NAME, StudioShellState},
    },
};
use std::collections::BTreeMap;

/// Live Studio & Advanced Surfacing state owned by `DesktopOwner`.
#[derive(Clone, Debug)]
pub(in crate::owner) struct DesktopSurfacingStudioState {
    pub studio_shell: StudioShellState,
    pub symmetry: SymmetryLayerState,
    pub symmetric_geometry_count: usize,
    pub pivot: ObjectPivot,
    pub active_session: Option<SurfacingToolSession>,
    pub diagnostic_shader_params: DiagnosticShaderParams,
    pub show_isoparms: bool,
    pub isoparm_display_spans: u8,
    pub control_panel_open: bool,
}

impl Default for DesktopSurfacingStudioState {
    fn default() -> Self {
        Self {
            studio_shell: StudioShellState::default(),
            symmetry: SymmetryLayerState::new(DEFAULT_LAYER_NAME, SymmetryPlane::world_xz()),
            symmetric_geometry_count: 0,
            pivot: ObjectPivot::default(),
            active_session: None,
            diagnostic_shader_params: DiagnosticShaderParams::default(),
            show_isoparms: true,
            isoparm_display_spans: DEFAULT_ISOPARM_DISPLAY_SPANS,
            control_panel_open: false,
        }
    }
}

/// Active interactive Class-A surfacing tool session with editable parameters and optional
/// picked document geometry inputs (Section 1 / S14).
#[derive(Clone, Debug, PartialEq)]
pub struct SurfacingToolSession {
    pub tool: GuiSurfacingToolKind,
    pub params: BTreeMap<String, f64>,
    pub picked_inputs: Vec<PickedSurfacingInput>,
    pub placed_points: Vec<[f64; 3]>,
    pub pick_mode: bool,
}

impl SurfacingToolSession {
    /// Start a new interactive session in pick mode (requiring picked inputs before Accept).
    #[allow(dead_code)]
    pub fn new_pick_mode(tool: GuiSurfacingToolKind) -> Self {
        let mut session = Self::new(tool);
        session.pick_mode = true;
        session
    }
    /// Start a new interactive session populated with sensible Class-A defaults.
    pub fn new(tool: GuiSurfacingToolKind) -> Self {
        let mut params = BTreeMap::new();
        match tool {
            GuiSurfacingToolKind::Skin => {
                params.insert("width".into(), 4.0);
                params.insert("length".into(), 4.0);
                params.insert("crown".into(), 0.0);
                params.insert("sections".into(), 2.0);
            }
            GuiSurfacingToolKind::Rail => {
                params.insert("width".into(), 4.0);
                params.insert("height".into(), 2.0);
                params.insert("crown".into(), 0.0);
            }
            GuiSurfacingToolKind::Square => {
                params.insert("width".into(), 4.0);
                params.insert("length".into(), 4.0);
                params.insert("crown".into(), 0.0);
            }
            GuiSurfacingToolKind::SurfaceRevolve => {
                params.insert("radius".into(), 2.0);
                params.insert("height".into(), 3.0);
                params.insert("angle_deg".into(), 180.0);
            }
            GuiSurfacingToolKind::SurfacePrimitive => {
                params.insert("primitive_kind".into(), 0.0);
                params.insert("width".into(), 4.0);
                params.insert("depth".into(), 4.0);
                params.insert("height".into(), 4.0);
                params.insert("radius".into(), 2.0);
                params.insert("top_radius".into(), 1.0);
                params.insert("major_radius".into(), 4.0);
                params.insert("minor_radius".into(), 1.0);
            }
            GuiSurfacingToolKind::SurfaceFillet => {
                params.insert("radius".into(), 1.0);
                params.insert("form_factor".into(), 1.0);
                params.insert("u_samples".into(), 9.0);
            }
            GuiSurfacingToolKind::TrimSurface => {
                params.insert("width".into(), 4.0);
                params.insert("height".into(), 4.0);
                params.insert("u_min".into(), 0.2);
                params.insert("u_max".into(), 0.8);
                params.insert("v_min".into(), 0.2);
                params.insert("v_max".into(), 0.8);
            }
            GuiSurfacingToolKind::UntrimSurface => {
                params.insert("width".into(), 4.0);
                params.insert("height".into(), 4.0);
                params.insert("face_index".into(), 0.0);
            }
            GuiSurfacingToolKind::ExtendSurface => {
                params.insert("width".into(), 4.0);
                params.insert("height".into(), 4.0);
                params.insert("distance".into(), 2.0);
                params.insert("mode".into(), 0.0);
            }
            GuiSurfacingToolKind::AlignSurface => {
                params.insert("gap".into(), 0.2);
                params.insert("continuity".into(), 2.0);
            }
            GuiSurfacingToolKind::RebuildSurface => {
                params.insert("width".into(), 4.0);
                params.insert("height".into(), 4.0);
                params.insert("u_degree".into(), 3.0);
                params.insert("v_degree".into(), 3.0);
                params.insert("u_spans".into(), 2.0);
                params.insert("v_spans".into(), 2.0);
            }
            GuiSurfacingToolKind::FairSurface => {
                params.insert("smoothing_factor".into(), 0.5);
                params.insert("iterations".into(), 6.0);
                params.insert("lock_boundary".into(), 1.0);
            }
            GuiSurfacingToolKind::SubdSurface => {
                params.insert("width".into(), 4.0);
                params.insert("depth".into(), 4.0);
                params.insert("height".into(), 4.0);
                params.insert("subdiv_levels".into(), 2.0);
                params.insert("crease_sharpness".into(), 0.0);
            }
            GuiSurfacingToolKind::CvCurve | GuiSurfacingToolKind::EditPointCurve => {
                params.insert("length".into(), 4.0);
                params.insert("height".into(), 1.0);
                params.insert("degree".into(), 3.0);
            }
            GuiSurfacingToolKind::BlendCurve => {
                params.insert("gap".into(), 2.0);
                params.insert("continuity".into(), 2.0);
                params.insert("scale".into(), 1.0);
            }
            GuiSurfacingToolKind::KeypointCurve => {
                params.insert("kind".into(), 0.0);
                params.insert("radius".into(), 2.0);
                params.insert("length".into(), 4.0);
            }
            GuiSurfacingToolKind::CurveFillet => {
                params.insert("radius".into(), 1.0);
                params.insert("length".into(), 4.0);
            }
            GuiSurfacingToolKind::ReverseCurve
            | GuiSurfacingToolKind::RebuildCurve
            | GuiSurfacingToolKind::FairCurve
            | GuiSurfacingToolKind::PlanarizeCurve => {
                params.insert("length".into(), 4.0);
                params.insert("height".into(), 1.0);
            }
            GuiSurfacingToolKind::ProjectCos => {
                params.insert("width".into(), 4.0);
                params.insert("height".into(), 4.0);
            }
            GuiSurfacingToolKind::OffsetCurve => {
                params.insert("length".into(), 4.0);
                params.insert("distance".into(), 1.0);
            }
            GuiSurfacingToolKind::LatticeFfd => {
                params.insert("width".into(), 4.0);
                params.insert("height".into(), 4.0);
                params.insert("displacement".into(), 0.8);
            }
            GuiSurfacingToolKind::BendDeform => {
                params.insert("width".into(), 4.0);
                params.insert("height".into(), 4.0);
                params.insert("angle_deg".into(), 20.0);
            }
            GuiSurfacingToolKind::TwistDeform => {
                params.insert("width".into(), 4.0);
                params.insert("height".into(), 4.0);
                params.insert("rate_deg".into(), 15.0);
            }
            GuiSurfacingToolKind::TaperDeform => {
                params.insert("width".into(), 4.0);
                params.insert("height".into(), 4.0);
                params.insert("factor".into(), 0.15);
            }
            GuiSurfacingToolKind::StretchDeform => {
                params.insert("width".into(), 4.0);
                params.insert("height".into(), 4.0);
                params.insert("scale".into(), 1.5);
            }
            GuiSurfacingToolKind::MeshSmooth => {
                params.insert("width".into(), 4.0);
                params.insert("iterations".into(), 3.0);
            }
            GuiSurfacingToolKind::MeshReduce => {
                params.insert("width".into(), 4.0);
                params.insert("target_triangles".into(), 12.0);
            }
            GuiSurfacingToolKind::MeshHoleFill => {
                params.insert("width".into(), 4.0);
            }
            GuiSurfacingToolKind::MeshOffset => {
                params.insert("width".into(), 4.0);
                params.insert("distance".into(), 0.5);
            }
            GuiSurfacingToolKind::FitNurbsFromMesh => {
                params.insert("width".into(), 4.0);
                params.insert("u_degree".into(), 3.0);
                params.insert("v_degree".into(), 3.0);
            }
        }
        Self {
            tool,
            params,
            picked_inputs: Vec::new(),
            placed_points: Vec::new(),
            pick_mode: false,
        }
    }

    /// Return `true` when this tool places 3D curve points directly via viewport clicks.
    pub fn is_point_placement_curve_tool(&self) -> bool {
        matches!(
            self.tool,
            GuiSurfacingToolKind::CvCurve
                | GuiSurfacingToolKind::EditPointCurve
                | GuiSurfacingToolKind::KeypointCurve
        )
    }

    /// Append a viewport-placed 3D control/edit/key point to this session.
    pub fn add_placed_point(&mut self, point: [f64; 3]) {
        self.placed_points.push(point);
    }

    /// Update a parameter on this active tool session.
    pub fn set_param(&mut self, key: &str, value: f64) -> Result<(), String> {
        if !value.is_finite() {
            return Err(format!(
                "set surfacing tool param '{key}': value must be finite"
            ));
        }
        if !self.params.contains_key(key) {
            return Err(format!(
                "set surfacing tool param: unknown parameter '{key}' for {:?}",
                self.tool
            ));
        }
        self.params.insert(key.to_string(), value);
        Ok(())
    }

    /// Build and validate the `SurfacingFeatureDefinition` for this session.
    pub fn build_definition(&self, origin: [f64; 3]) -> Result<SurfacingFeatureDefinition, String> {
        let operation = self.build_operation(origin)?;
        SurfacingFeatureDefinition::new(operation)
    }

    pub(super) fn param(&self, key: &str) -> Result<f64, String> {
        self.params
            .get(key)
            .copied()
            .filter(|v| v.is_finite())
            .ok_or_else(|| {
                format!(
                    "surfacing tool {:?}: missing finite param '{key}'",
                    self.tool
                )
            })
    }

    pub(super) fn positive(&self, key: &str) -> Result<f64, String> {
        let v = self.param(key)?;
        if v <= 0.0 {
            return Err(format!(
                "surfacing tool {:?}: parameter '{key}' must be > 0 (got {v})",
                self.tool
            ));
        }
        Ok(v)
    }

    pub(super) fn usize_param(&self, key: &str, min: usize, max: usize) -> Result<usize, String> {
        let raw = self.param(key)?;
        let rounded = raw.round();
        if (raw - rounded).abs() > 1e-6 || rounded < min as f64 || rounded > max as f64 {
            return Err(format!(
                "surfacing tool {:?}: parameter '{key}' must be an integer in {min}..={max} (got {raw})",
                self.tool
            ));
        }
        Ok(rounded as usize)
    }
}

/// Map any tool-staging `GuiAdvancedSurfacingAction` to its `GuiSurfacingToolKind`.
pub(super) fn tool_kind_for_action(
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
        A::DeformLatticeFfd => K::LatticeFfd,
        A::DeformBend => K::BendDeform,
        A::DeformTwist => K::TwistDeform,
        A::DeformTaper => K::TaperDeform,
        A::DeformStretch => K::StretchDeform,
        A::MeshSmooth => K::MeshSmooth,
        A::MeshReduce => K::MeshReduce,
        A::MeshHoleFill => K::MeshHoleFill,
        A::MeshOffset => K::MeshOffset,
        A::FitNurbsFromMesh => K::FitNurbsFromMesh,
        _ => return None,
    })
}

/// Allocate the next unique browser name (`Skin1`, `SurfaceFillet1`, `SubdSurface1`, etc.).
pub(super) fn next_surfacing_feature_name(snapshot: &DocumentSnapshot, prefix: &str) -> String {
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

pub(super) fn gui_to_model_shader_mode(mode: GuiDiagnosticShaderMode) -> DiagnosticShaderMode {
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

pub(super) fn model_to_gui_shader_mode(mode: DiagnosticShaderMode) -> GuiDiagnosticShaderMode {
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

pub(super) fn session_surface_pick_filter(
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

pub(super) fn gui_surface_pick_filter(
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
