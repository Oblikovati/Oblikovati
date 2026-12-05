// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Class-A surfacing tool session state, parameter validation, and
//! Studio enum conversions for `DesktopOwner` (M49 Step 8A; #4251-#4254, #4257, #4261).

#[path = "owner_surfacing_builders.rs"]
mod builders;
#[path = "owner_surfacing_builders_ext.rs"]
mod builders_ext;
#[path = "owner_surfacing_conversions.rs"]
mod conversions;
#[path = "owner_surfacing_edit.rs"]
mod edit;
#[path = "owner_surfacing_pick_candidates.rs"]
mod pick_candidates;
#[path = "owner_surfacing_picks.rs"]
mod picks;
#[path = "owner_surfacing_tool_options.rs"]
mod tool_options;

pub(super) use conversions::{
    gui_surface_pick_filter, gui_to_model_shader_mode, model_to_gui_shader_mode,
    next_surfacing_feature_name, session_surface_pick_filter, tool_kind_for_action,
};
pub(super) use pick_candidates::{apply_pick_action, pick_ui_snapshot};
pub use picks::{PickedSurfacingInput, SurfacingCandidateKind};

use oblikovati_gui::{
    DEFAULT_ISOPARM_DISPLAY_SPANS, DiagnosticShaderParams, GuiSurfacingToolKind,
    tool_requires_picks,
};
use oblikovati_model::{
    feature::{FeatureId, surfacing_feature::SurfacingFeatureDefinition},
    surfacing::{
        KnotSpacing, ObjectPivot, SymmetryLayerState, SymmetryPlane,
        studio::{DEFAULT_LAYER_NAME, StudioShellState, StudioWorkspaceState},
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
    pub show_curvature_comb: bool,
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
            show_curvature_comb: false,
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

/// Active interactive Class-A surfacing tool session with editable parameters,
/// parametric expressions, optional in-place edit target, and picked document geometry inputs.
#[derive(Clone, Debug, PartialEq)]
pub struct SurfacingToolSession {
    pub tool: GuiSurfacingToolKind,
    pub params: BTreeMap<String, f64>,
    pub param_expressions: BTreeMap<String, String>,
    pub editing_feature: Option<FeatureId>,
    pub picked_inputs: Vec<PickedSurfacingInput>,
    pub placed_points: Vec<[f64; 3]>,
    pub last_snap_label: Option<String>,
    pub pick_mode: bool,
}

impl SurfacingToolSession {
    /// Start a new interactive session in pick mode (requiring picked inputs before OK).
    #[allow(dead_code)]
    pub fn new_pick_mode(tool: GuiSurfacingToolKind) -> Self {
        let mut session = Self::new(tool);
        session.pick_mode = true;
        session
    }

    /// Start a new interactive session populated with Class-A defaults and strict pick gating.
    pub fn new(tool: GuiSurfacingToolKind) -> Self {
        let mut params = BTreeMap::new();
        for field in oblikovati_gui::tool_option_schema(tool) {
            params.insert(field.key.into(), field.default_value);
        }
        Self {
            tool,
            params,
            param_expressions: BTreeMap::new(),
            editing_feature: None,
            picked_inputs: Vec::new(),
            placed_points: Vec::new(),
            last_snap_label: None,
            pick_mode: tool_requires_picks(tool),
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

    /// Append a typed 3D coordinate (`ABS` or `REL` to the previous point) to a point-placement curve session.
    pub fn add_curve_point_coordinate(
        &mut self,
        x: f64,
        y: f64,
        z: f64,
        relative: bool,
    ) -> Result<[f64; 3], String> {
        if !self.is_point_placement_curve_tool() {
            return Err(format!(
                "add curve point coordinate: active tool {:?} does not accept curve points",
                self.tool
            ));
        }
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return Err(format!(
                "add curve point coordinate: coordinates ({x}, {y}, {z}) must be finite"
            ));
        }
        let point = if relative {
            let base = self.placed_points.last().copied().unwrap_or([0.0; 3]);
            [base[0] + x, base[1] + y, base[2] + z]
        } else {
            [x, y, z]
        };
        if self.tool == GuiSurfacingToolKind::EditPointCurve
            && let Some(&prev) = self.placed_points.last()
        {
            let dx = point[0] - prev[0];
            let dy = point[1] - prev[1];
            let dz = point[2] - prev[2];
            if (dx * dx + dy * dy + dz * dz).sqrt() <= 1e-9 {
                return Err(
                    "add curve point coordinate: consecutive edit points cannot coincide"
                        .to_string(),
                );
            }
        }
        self.placed_points.push(point);
        Ok(point)
    }

    /// Remove the most recently placed point from a point-placement curve session.
    pub fn undo_last_curve_point(&mut self) -> Result<bool, String> {
        if !self.is_point_placement_curve_tool() {
            return Err(format!(
                "undo last curve point: active tool {:?} does not accept curve points",
                self.tool
            ));
        }
        self.last_snap_label = None;
        Ok(self.placed_points.pop().is_some())
    }

    pub(super) fn curve_knot_spacing(&self) -> KnotSpacing {
        let idx = self
            .params
            .get("knot_spacing")
            .copied()
            .unwrap_or(0.0)
            .round()
            .max(0.0) as usize;
        KnotSpacing::from_index(idx)
    }

    pub(super) fn curve_progressive_degree(&self) -> bool {
        self.params
            .get("progressive_degree")
            .copied()
            .unwrap_or(0.0)
            != 0.0
    }

    /// Update a parameter on this active tool session.
    pub fn set_param(&mut self, key: &str, value: f64) -> Result<(), String> {
        if !value.is_finite() {
            return Err(format!(
                "set surfacing tool param '{key}': value must be finite"
            ));
        }
        // Backwards-compatible aliases for legacy BlendCurve single continuity/scale keys.
        if self.tool == GuiSurfacingToolKind::BlendCurve {
            if key == "continuity" {
                self.params.insert("continuity".to_string(), value);
                self.params.insert("start_continuity".to_string(), value);
                self.params.insert("end_continuity".to_string(), value);
                return Ok(());
            }
            if key == "scale" {
                self.params.insert("scale".to_string(), value);
                self.params.insert("start_scale".to_string(), value);
                self.params.insert("end_scale".to_string(), value);
                return Ok(());
            }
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
