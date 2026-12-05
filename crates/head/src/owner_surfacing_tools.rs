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
pub use picks::{PickedSurfacingInput, SurfacingCandidateKind};

use oblikovati_gui::{
    DEFAULT_ISOPARM_DISPLAY_SPANS, DiagnosticShaderParams, GuiAdvancedSurfacingAction,
    GuiDiagnosticShaderMode, GuiSurfacePickFilter, GuiSurfacingToolKind,
};
use oblikovati_model::{
    feature::surfacing_feature::SurfacingFeatureDefinition,
    history::DocumentSnapshot,
    surfacing::{
        ContinuityOrder, ObjectPivot, SurfaceStructureMode, SymmetryLayerState, SymmetryPlane,
        align_rebuild::{AlignModifyMode, AlignSurfaceOptions},
        diagnostics::DiagnosticShaderMode,
        fillets_blends::SurfaceFilletMode,
        primary_surfaces::{SkinCrownMode, SkinOptions},
        studio::{DEFAULT_LAYER_NAME, StudioShellState, StudioWorkspaceState},
        symmetry::SurfaceBoundaryEdge,
        trim_extend::{ExtendMode, TrimKeepRegion},
    },
};
use std::collections::BTreeMap;

/// Live Studio & Advanced Surfacing state owned by `DesktopOwner`.
#[derive(Clone, Debug)]
pub(in crate::owner) struct DesktopSurfacingStudioState {
    pub studio_shell: StudioShellState,
    pub studio_workspace: StudioWorkspaceState,
    pub symmetry: SymmetryLayerState,
    pub symmetric_geometry_count: usize,
    pub pivot: ObjectPivot,
    pub active_session: Option<SurfacingToolSession>,
    pub diagnostic_shader_params: DiagnosticShaderParams,
    pub show_isoparms: bool,
    pub isoparm_display_spans: u8,
    pub control_panel_open: bool,
    pub symmetry_options_open: bool,
    pub show_pivot_marker: bool,
    pub local_axes_active: bool,
    pub active_cplane_feature_id: Option<oblikovati_model::feature::FeatureId>,
    pub nav_eval: super::nav_eval::DesktopSurfacingNavEvalState,
    pub workspace: super::workspace::StudioWorkspaceHost,
}

impl Default for DesktopSurfacingStudioState {
    fn default() -> Self {
        Self {
            studio_shell: StudioShellState::default(),
            studio_workspace: StudioWorkspaceState::default(),
            symmetry: SymmetryLayerState::new(DEFAULT_LAYER_NAME, SymmetryPlane::world_xz()),
            symmetric_geometry_count: 0,
            pivot: ObjectPivot::default(),
            active_session: None,
            diagnostic_shader_params: DiagnosticShaderParams::default(),
            show_isoparms: true,
            isoparm_display_spans: DEFAULT_ISOPARM_DISPLAY_SPANS,
            control_panel_open: false,
            symmetry_options_open: false,
            show_pivot_marker: false,
            local_axes_active: false,
            active_cplane_feature_id: None,
            nav_eval: super::nav_eval::DesktopSurfacingNavEvalState::default(),
            workspace: super::workspace::StudioWorkspaceHost::default(),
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
        for field in oblikovati_gui::tool_option_schema(tool) {
            params.insert(field.key.into(), field.default_value);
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

    pub(super) fn skin_options(&self) -> Option<SkinOptions> {
        let crown_val = self.param("crown").unwrap_or(0.0);
        let crown_mode = self.params.get("crown_mode").copied().unwrap_or(0.0).round() as usize;
        let crown = if crown_val.abs() > 1e-9 {
            match crown_mode {
                1 => SkinCrownMode::Absolute(crown_val),
                _ => SkinCrownMode::Proportional(crown_val),
            }
        } else {
            SkinCrownMode::Off
        };
        let flow = |key: &str| match self.params.get(key).copied().unwrap_or(0.0).round() as usize {
            1 => ContinuityOrder::G1Tangent,
            2 => ContinuityOrder::G2Curvature,
            _ => ContinuityOrder::FreeBoundary,
        };
        let start_continuity = flow("flow_control_start");
        let end_continuity = flow("flow_control_end");
        let structure = match self.params.get("topology").copied().unwrap_or(0.0).round() as usize {
            1 => SurfaceStructureMode::MultipleSurfaces,
            _ => SurfaceStructureMode::SingleSurface,
        };
        let explicit_control = self.params.get("explicit_control").copied().unwrap_or(0.0) != 0.0;
        let rebuild = self.params.get("rebuild").copied().unwrap_or(0.0) != 0.0;
        let rebuild_spans = self
            .params
            .get("rebuild_spans")
            .copied()
            .unwrap_or(4.0)
            .round()
            .clamp(1.0, 32.0) as usize;
        let min_span = self.params.get("min_span").copied().unwrap_or(0.01).max(1e-4);
        let has_custom = !matches!(crown, SkinCrownMode::Off)
            || explicit_control
            || rebuild
            || start_continuity != ContinuityOrder::FreeBoundary
            || end_continuity != ContinuityOrder::FreeBoundary
            || (min_span - 0.01).abs() > 1e-6;
        has_custom.then(|| SkinOptions {
            crown,
            explicit_control,
            rebuild_spans: rebuild.then_some(rebuild_spans),
            min_span_length: min_span,
            structure,
            start_continuity,
            end_continuity,
            ..Default::default()
        })
    }

    pub(super) fn extend_options(&self) -> Result<(ExtendMode, SurfaceBoundaryEdge, bool), String> {
        let mode = match self.usize_param("mode", 0, 3)? {
            0 => ExtendMode::Linear,
            1 => ExtendMode::Extrapolate,
            2 => ExtendMode::Circular,
            _ => ExtendMode::AlongEdge,
        };
        let edge = match self.usize_param("edge", 0, 3).unwrap_or(1) {
            0 => SurfaceBoundaryEdge::UMin,
            1 => SurfaceBoundaryEdge::UMax,
            2 => SurfaceBoundaryEdge::VMin,
            _ => SurfaceBoundaryEdge::VMax,
        };
        let merge = self.params.get("merge").copied().unwrap_or(0.0) != 0.0;
        Ok((mode, edge, merge))
    }

    pub(super) fn trim_keep_region(&self) -> Result<TrimKeepRegion, String> {
        Ok(match self.usize_param("trim_type", 0, 2).unwrap_or(0) {
            1 => TrimKeepRegion::KeepOutside,
            2 => TrimKeepRegion::Divide,
            _ => TrimKeepRegion::KeepInside,
        })
    }

    pub(super) fn align_continuity(&self) -> Result<ContinuityOrder, String> {
        Ok(match self.usize_param("continuity", 0, 3)? {
            0 => ContinuityOrder::G0Position,
            1 => ContinuityOrder::G1Tangent,
            2 => ContinuityOrder::G2Curvature,
            _ => ContinuityOrder::G3CurvatureRate,
        })
    }

    pub(super) fn align_options(&self) -> Result<AlignSurfaceOptions, String> {
        let modify = match self.usize_param("modify", 0, 1).unwrap_or(0) {
            1 => AlignModifyMode::Edge,
            _ => AlignModifyMode::Project,
        };
        let tangent_scale = self.positive("tangent_scale")?;
        let curvature_scale = self.positive("curvature_scale")?;
        Ok(AlignSurfaceOptions {
            modify,
            tangent_scale,
            curvature_scale,
        })
    }

    pub(super) fn rebuild_options(&self) -> Result<(bool, Option<f64>), String> {
        let non_rational = self.params.get("non_rational").copied().unwrap_or(0.0) != 0.0;
        let max_dev_raw = self.params.get("max_deviation").copied().unwrap_or(0.0);
        if !max_dev_raw.is_finite() || max_dev_raw < 0.0 {
            return Err(format!(
                "surfacing tool {:?}: max_deviation must be finite and >= 0 (got {max_dev_raw})",
                self.tool
            ));
        }
        let max_deviation = (max_dev_raw > 0.0).then_some(max_dev_raw);
        Ok((non_rational, max_deviation))
    }

    pub(super) fn continuity_param(&self, key: &str) -> ContinuityOrder {
        match self.params.get(key).copied().unwrap_or(1.0).round() as usize {
            0 => ContinuityOrder::G0Position,
            1 => ContinuityOrder::G1Tangent,
            2 => ContinuityOrder::G2Curvature,
            _ => ContinuityOrder::G3CurvatureRate,
        }
    }

    pub(super) fn deform_options(&self) -> (u8, f64, f64, Option<[usize; 3]>) {
        let axis = (self.params.get("axis").copied().unwrap_or(0.0).round() as i32).clamp(0, 2) as u8;
        let range_min = self.params.get("range_min").copied().unwrap_or(0.0).clamp(0.0, 0.99);
        let range_max = self
            .params
            .get("range_max")
            .copied()
            .unwrap_or(1.0)
            .clamp(range_min + 0.01, 1.0);
        let lattice_counts = (self.tool == GuiSurfacingToolKind::LatticeFfd).then(|| {
            let lu = self.params.get("lattice_u").copied().unwrap_or(3.0).round().clamp(2.0, 8.0) as usize;
            let lv = self.params.get("lattice_v").copied().unwrap_or(3.0).round().clamp(2.0, 8.0) as usize;
            let lw = self.params.get("lattice_w").copied().unwrap_or(2.0).round().clamp(2.0, 8.0) as usize;
            [lu, lv, lw]
        });
        (axis, range_min, range_max, lattice_counts)
    }

    pub(super) fn fillet_options(
        &self,
    ) -> Result<(SurfaceFilletMode, ContinuityOrder, bool, bool), String> {
        let mode = match self.usize_param("section_mode", 0, 5).unwrap_or(1) {
            0 => SurfaceFilletMode::G0Chamfer,
            1 => SurfaceFilletMode::Circular,
            2 => SurfaceFilletMode::G1Tangent,
            3 => SurfaceFilletMode::Chordal,
            4 => SurfaceFilletMode::G2Curvature,
            _ => SurfaceFilletMode::G3Curvature,
        };
        let continuity = match self.usize_param("continuity", 0, 3).unwrap_or(1) {
            0 => ContinuityOrder::G0Position,
            1 => ContinuityOrder::G1Tangent,
            2 => ContinuityOrder::G2Curvature,
            _ => ContinuityOrder::G3CurvatureRate,
        };
        let flip_a = self.params.get("flip_normal_a").copied().unwrap_or(0.0) != 0.0;
        let flip_b = self.params.get("flip_normal_b").copied().unwrap_or(1.0) != 0.0;
        Ok((mode, continuity, flip_a, flip_b))
    }

    pub(super) fn fair_options(&self) -> (bool, bool, f64) {
        let smooth_u = self.params.get("smooth_u").copied().unwrap_or(1.0) != 0.0;
        let smooth_v = self.params.get("smooth_v").copied().unwrap_or(1.0) != 0.0;
        let edge_influence = self
            .params
            .get("edge_influence")
            .copied()
            .unwrap_or(1.0)
            .clamp(0.0, 1.0);
        (smooth_u, smooth_v, edge_influence)
    }

    pub(super) fn revolve_axis_dir(&self) -> [f64; 3] {
        match self.params.get("axis").copied().unwrap_or(0.0).round() as usize {
            1 => [1.0, 0.0, 0.0],
            2 => [0.0, 1.0, 0.0],
            _ => [0.0, 0.0, 1.0],
        }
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
        A::NurbsToMesh => K::NurbsToMesh,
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
