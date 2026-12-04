// SPDX-License-Identifier: GPL-2.0-only
//! Live Advanced Surfacing & Studio shell state and command wiring on `DesktopOwner` (M49, #4248/#4255/#4260/#4261).

#[path = "owner_surfacing_tools.rs"]
mod tools;

use oblikovati_gui::{
    DiagnosticShaderParams, GuiAdvancedSurfacingAction, GuiAdvancedSurfacingState,
    GuiConstructionPlaneMode, GuiSurfacingToolKind, GuiSymmetryPlanePreset,
    clamp_isoparm_display_spans,
};
use oblikovati_model::feature::AuthoredFeature;
use oblikovati_model::surfacing::{
    ConstructionPlaneAid, ConstructionPlaneMode, ObjectPivot, SymmetryLayerState, SymmetryPlane,
    studio::StudioShellState,
};
pub(super) use tools::{DesktopSurfacingStudioState, SurfacingToolSession};
use tools::{
    apply_pick_action, gui_surface_pick_filter, gui_to_model_shader_mode,
    model_to_gui_shader_mode, next_surfacing_feature_name, pick_ui_snapshot,
    session_surface_pick_filter, tool_kind_for_action,
};

impl_desktop_owner! {
    /// Inspect the active surface/NURBS pick filter on this desktop owner (#4248).
    pub fn surface_pick_filter(&self) -> &oblikovati_session::selection::SurfacePickFilter {
        &self.surface_pick_filter
    }

    /// Inspect live CV/Hull display overlay flags `(show_cvs, show_hulls)` for viewport rendering (#4260).
    pub fn surfacing_overlay_flags(&self) -> (bool, bool) {
        (
            self.surfacing_studio.studio_shell.show_cvs,
            self.surfacing_studio.studio_shell.show_hulls,
        )
    }

    /// Inspect live isoparm display settings `(show_isoparms, isoparm_display_spans)` (#4260).
    pub fn surfacing_isoparm_settings(&self) -> (bool, u8) {
        (
            self.surfacing_studio.show_isoparms,
            self.surfacing_studio.isoparm_display_spans,
        )
    }

    /// Inspect the active surfacing transform pivot on this desktop owner (#4249).
    pub fn surfacing_pivot(&self) -> ObjectPivot {
        self.surfacing_studio.pivot
    }

    /// Inspect the active layer symmetry modeling state on this desktop owner (#4249).
    pub fn surfacing_symmetry(&self) -> &SymmetryLayerState {
        &self.surfacing_studio.symmetry
    }

    /// Inspect the active Studio shell state on this desktop owner (#4260).
    pub fn studio_shell(&self) -> &StudioShellState {
        &self.surfacing_studio.studio_shell
    }

    /// Inspect the active interactive Class-A surfacing tool, if any (#4251).
    pub fn active_surfacing_tool(&self) -> Option<GuiSurfacingToolKind> {
        self.surfacing_studio
            .active_session
            .as_ref()
            .map(|session| session.tool)
    }

    /// Inspect the active calibrated diagnostic shading parameters (#4255, #4261).
    pub fn diagnostic_shader_params(&self) -> DiagnosticShaderParams {
        self.surfacing_studio.diagnostic_shader_params
    }

    pub(super) fn gui_advanced_surfacing_state(&self) -> GuiAdvancedSurfacingState {
        let studio = &self.surfacing_studio;
        let snapshot = self
            .files
            .workspace()
            .active_document()
            .and_then(|doc| self.files.workspace().session(doc).ok())
            .map(|session| session.snapshot());
        let picks = pick_ui_snapshot(studio.active_session.as_ref(), snapshot);
        GuiAdvancedSurfacingState {
            workspace_enabled: self.advanced_surfacing_enabled,
            pick_filter: gui_surface_pick_filter(&self.surface_pick_filter),
            active_construction_plane: self
                .construction_aids
                .active_plane()
                .map(|plane| plane.name.clone()),
            active_diagnostic_shader: self.diagnostic_shader.map(model_to_gui_shader_mode),
            diagnostic_shader_params: studio.diagnostic_shader_params,
            symmetry_active: studio.symmetry.enabled,
            symmetry_display_suspended: studio.symmetry.display_suspended,
            symmetry_plane_name: studio.symmetry.plane.name.clone(),
            symmetric_geometry_count: studio.symmetric_geometry_count,
            show_isoparms: studio.show_isoparms,
            isoparm_display_spans: studio.isoparm_display_spans,
            show_cvs: studio.studio_shell.show_cvs,
            show_hulls: studio.studio_shell.show_hulls,
            control_panel_open: studio.control_panel_open,
            active_surface_info: self.active_surfacing_surface_info(),
            layer_count: studio.studio_shell.layers.len(),
            active_pivot_origin: studio.pivot.origin,
            active_surfacing_tool: studio.active_session.as_ref().map(|s| s.tool),
            active_tool_params: studio
                .active_session
                .as_ref()
                .map(|s| s.params.clone())
                .unwrap_or_default(),
            active_tool_pick_mode: picks.pick_mode,
            active_tool_picked_labels: picks.picked_labels,
            active_tool_required_picks: picks.required_picks,
            active_tool_max_picks: picks.max_picks,
            active_tool_required_label: picks.required_label,
            active_tool_can_accept: picks.can_accept,
            available_pick_candidates: picks.candidates,
        }
    }

    pub(super) fn advanced_surfacing_action(
        &mut self,
        action: GuiAdvancedSurfacingAction,
    ) -> Result<bool, String> {
        use GuiAdvancedSurfacingAction::*;
        let state = self.gui_command_snapshot()?;
        if !action.enabled(&state) {
            return Err(format!(
                "advanced surfacing action {action:?}: expected an idle part document"
            ));
        }
        if let CreateSurfacePrimitiveKind(kind) = action {
            let mut session = SurfacingToolSession::new(GuiSurfacingToolKind::SurfacePrimitive);
            session.set_param("primitive_kind", kind.index() as f64)?;
            self.surfacing_studio.active_session = Some(session);
            self.command_notice = Some(crate::DesktopCommandNotice::Ready);
            return Ok(true);
        }
        if let Some(tool) = tool_kind_for_action(&action) {
            return self.stage_surfacing_tool(tool);
        }
        match action {
            SetWorkspaceEnabled(enabled) => {
                if self.advanced_surfacing_enabled == enabled {
                    return Ok(false);
                }
                self.advanced_surfacing_enabled = enabled;
                Ok(true)
            }
            SetPickFilter(mode) => {
                let next = session_surface_pick_filter(mode);
                if self.surface_pick_filter == next {
                    return Ok(false);
                }
                self.surface_pick_filter = next;
                Ok(true)
            }
            ClearSelection => {
                self.surface_pick_filter = oblikovati_session::selection::SurfacePickFilter::All;
                Ok(true)
            }
            CreateConstructionPlane(mode) => self.create_construction_plane(mode),
            ToggleConstructionPlane => {
                self.construction_aids.toggle_active_plane();
                Ok(true)
            }
            PromoteConstructionPlane => self.promote_active_construction_plane(),
            SetSurfacingToolParam { key, value } => self.set_surfacing_tool_param(&key, value),
            SetSurfacingPickMode(_) | AddSurfacingPickCandidate(_) | ClearSurfacingPicks => {
                let snapshot = self
                    .files
                    .workspace()
                    .active_document()
                    .and_then(|doc| self.files.workspace().session(doc).ok())
                    .map(|session| session.snapshot());
                let changed = match apply_pick_action(
                    self.surfacing_studio.active_session.as_mut(),
                    snapshot,
                    &action,
                ) {
                    Ok(changed) => changed,
                    Err(cause) => {
                        self.command_notice =
                            Some(crate::DesktopCommandNotice::SelectionFailed {
                                cause: cause.clone(),
                            });
                        return Err(cause);
                    }
                };
                if changed {
                    self.part_scenes.invalidate_presentation();
                }
                Ok(changed)
            }
            AcceptSurfacingTool => self.accept_surfacing_tool(),
            CancelSurfacingTool => {
                if self.surfacing_studio.active_session.take().is_some() {
                    self.part_scenes.invalidate_presentation();
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            CenterPivot => self.center_surfacing_pivot(),
            ToggleSymmetry => {
                let next = !self.surfacing_studio.symmetry.enabled;
                self.surfacing_studio.symmetry.set_enabled(next);
                let active_layer = self.surfacing_studio.studio_shell.layers.active_layer_id();
                let _ = self
                    .surfacing_studio
                    .studio_shell
                    .layers
                    .set_symmetry(active_layer, next);
                Ok(true)
            }
            ToggleSuspendSymmetryDisplay => {
                let next = !self.surfacing_studio.symmetry.display_suspended;
                self.surfacing_studio.symmetry.set_display_suspended(next);
                Ok(true)
            }
            SetSymmetryPlane(preset) => self.set_symmetry_plane(preset),
            CreateSymmetricGeometry => self.create_symmetric_geometry(),
            ToggleIsoparmDisplay => {
                self.surfacing_studio.show_isoparms = !self.surfacing_studio.show_isoparms;
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            SetIsoparmDisplaySpans(spans) => {
                let next = clamp_isoparm_display_spans(spans);
                if self.surfacing_studio.isoparm_display_spans == next {
                    return Ok(false);
                }
                self.surfacing_studio.isoparm_display_spans = next;
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            ToggleSurfacingControlPanel => {
                self.surfacing_studio.control_panel_open =
                    !self.surfacing_studio.control_panel_open;
                Ok(true)
            }
            ToggleCvDisplay => {
                self.surfacing_studio.studio_shell.show_cvs =
                    !self.surfacing_studio.studio_shell.show_cvs;
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            ToggleHullDisplay => {
                self.surfacing_studio.studio_shell.show_hulls =
                    !self.surfacing_studio.studio_shell.show_hulls;
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            SetDiagnosticShader(mode) => {
                let next = mode.map(gui_to_model_shader_mode);
                if self.diagnostic_shader == next {
                    return Ok(false);
                }
                self.diagnostic_shader = next;
                self.surfacing_studio.studio_shell.diagnostic_shader = next;
                Ok(true)
            }
            SetDiagnosticShaderParams(params) => {
                let next = params.sanitized();
                if self.surfacing_studio.diagnostic_shader_params == next {
                    return Ok(false);
                }
                self.surfacing_studio.diagnostic_shader_params = next;
                Ok(true)
            }
            ApplyDiagnosticShaderPreset(preset) => {
                let next_mode = Some(gui_to_model_shader_mode(preset.mode()));
                let next_params = preset.apply(self.surfacing_studio.diagnostic_shader_params);
                if self.diagnostic_shader == next_mode
                    && self.surfacing_studio.diagnostic_shader_params == next_params
                {
                    return Ok(false);
                }
                self.diagnostic_shader = next_mode;
                self.surfacing_studio.studio_shell.diagnostic_shader = next_mode;
                self.surfacing_studio.diagnostic_shader_params = next_params;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn create_construction_plane(&mut self, mode: GuiConstructionPlaneMode) -> Result<bool, String> {
        let name = self.construction_aids.next_plane_name();
        let pivot = self.surfacing_studio.pivot;
        let plane = match mode {
            GuiConstructionPlaneMode::World => ConstructionPlaneAid::world(name),
            GuiConstructionPlaneMode::View => {
                ConstructionPlaneAid::from_view(name, pivot.origin, pivot.x_axis, pivot.y_axis)?
            }
            GuiConstructionPlaneMode::Slice => {
                let end = [
                    pivot.origin[0] + pivot.x_axis[0],
                    pivot.origin[1] + pivot.x_axis[1],
                    pivot.origin[2] + pivot.x_axis[2],
                ];
                ConstructionPlaneAid::from_slice(
                    name,
                    pivot.origin,
                    end,
                    pivot.z_axis,
                    pivot.x_axis,
                )?
            }
            GuiConstructionPlaneMode::ThreePoint => {
                let pts = self.construction_aids.points();
                let (p1, p2, p3) = if pts.len() >= 3 {
                    let n = pts.len();
                    (pts[n - 3].position, pts[n - 2].position, pts[n - 1].position)
                } else {
                    (
                        pivot.origin,
                        [
                            pivot.origin[0] + pivot.x_axis[0],
                            pivot.origin[1] + pivot.x_axis[1],
                            pivot.origin[2] + pivot.x_axis[2],
                        ],
                        [
                            pivot.origin[0] + pivot.y_axis[0],
                            pivot.origin[1] + pivot.y_axis[1],
                            pivot.origin[2] + pivot.y_axis[2],
                        ],
                    )
                };
                ConstructionPlaneAid::from_three_points(name, p1, p2, p3)?
            }
            GuiConstructionPlaneMode::Geom => {
                let frame = self
                    .construction_aids
                    .active_plane()
                    .map(|p| p.frame)
                    .unwrap_or_else(oblikovati_model::sketch::SketchPlane::xy);
                ConstructionPlaneAid::from_sketch_plane(name, frame, ConstructionPlaneMode::Geom)
            }
        };
        let idx = self.construction_aids.add_plane(plane);
        self.construction_aids.set_active_plane(Some(idx))?;
        Ok(true)
    }

    fn promote_active_construction_plane(&mut self) -> Result<bool, String> {
        let plane = self
            .construction_aids
            .active_plane()
            .cloned()
            .ok_or_else(|| "promote construction plane: no active construction plane".to_string())?;
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "promote construction plane: no active document".to_string())?;
        let definition = plane.to_work_plane_definition();
        let plane_name = plane.name.clone();
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Promote Construction Plane", |snapshot, ids| {
                let id = ids
                    .allocate_feature()
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                let feature = AuthoredFeature::datum(id, &plane_name, definition);
                snapshot
                    .work_geometry
                    .append(feature)
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                snapshot
                    .work_geometry
                    .set_datum_visible(id, true)
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                Ok::<_, oblikovati_api::Error>(id)
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn stage_surfacing_tool(&mut self, tool: GuiSurfacingToolKind) -> Result<bool, String> {
        if self
            .surfacing_studio
            .active_session
            .as_ref()
            .is_some_and(|session| session.tool == tool)
        {
            return Ok(false);
        }
        let mut session = SurfacingToolSession::new(tool);
        if session.required_picks().0 > 0 {
            session.pick_mode = true;
            if let Some(doc) = self.files.workspace().active_document() {
                self.seed_preselected_surfacing_picks(doc, &mut session);
            }
        }
        self.surfacing_studio.active_session = Some(session);
        self.command_notice = Some(crate::DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn set_surfacing_tool_param(&mut self, key: &str, value: f64) -> Result<bool, String> {
        let session = self
            .surfacing_studio
            .active_session
            .as_mut()
            .ok_or_else(|| "set surfacing tool param: no active surfacing tool session".to_string())?;
        session.set_param(key, value)?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    fn accept_surfacing_tool(&mut self) -> Result<bool, String> {
        let session = self
            .surfacing_studio
            .active_session
            .as_ref()
            .ok_or_else(|| "accept surfacing tool: no active surfacing tool session".to_string())?;
        if !session.can_accept() {
            let (required, label) = session.required_picks();
            return Err(format!(
                "surfacing tool {:?}: requires at least {required} picked {label} before Accept",
                session.tool
            ));
        }
        let origin = self.surfacing_studio.pivot.origin;
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or_else(|| "accept surfacing tool: no active document".to_string())?;
        let (definition, name, label) = {
            let snapshot = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?
                .snapshot();
            let definition = session.build_definition_from_snapshot(snapshot, origin)?;
            let prefix = definition.operation().default_feature_prefix();
            let label = format!("Create {}", definition.operation().browser_kind_name());
            let name = next_surfacing_feature_name(snapshot, prefix);
            (definition, name, label)
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run(&label, |snapshot, ids| {
                snapshot
                    .create_surfacing_feature(&name, definition, ids)
                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))
            })
            .map_err(|cause| cause.to_string())?;
        self.surfacing_studio.active_session = None;
        self.command_notice = Some(crate::DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn set_symmetry_plane(&mut self, preset: GuiSymmetryPlanePreset) -> Result<bool, String> {
        let plane = match preset {
            GuiSymmetryPlanePreset::Xz => SymmetryPlane::world_xz(),
            GuiSymmetryPlanePreset::Yz => SymmetryPlane::world_yz(),
            GuiSymmetryPlanePreset::Xy => SymmetryPlane::world_xy(),
            GuiSymmetryPlanePreset::ActiveConstructionPlane => {
                let cplane = self.construction_aids.active_plane().ok_or_else(|| {
                    "align symmetry plane: no active construction plane".to_string()
                })?;
                let wp = cplane.to_work_plane_definition();
                SymmetryPlane::from_work_plane_definition(&wp)
                    .ok_or_else(|| "align symmetry plane: expected a fixed plane frame".to_string())?
                    .with_name(cplane.name.clone())
            }
        };
        self.surfacing_studio.symmetry.set_plane(plane.clone());
        self.surfacing_studio
            .studio_shell
            .layers
            .set_symmetry_plane(plane);
        Ok(true)
    }

    fn create_symmetric_geometry(&mut self) -> Result<bool, String> {
        if !self.surfacing_studio.symmetry.enabled {
            return Err(
                "create symmetric geometry: enable Symmetric Modeling before realizing mirrored geometry"
                    .to_string(),
            );
        }
        SymmetryPlane::new(
            self.surfacing_studio.symmetry.plane.origin,
            self.surfacing_studio.symmetry.plane.normal,
        )?;
        self.surfacing_studio.symmetric_geometry_count += 1;
        self.command_notice = Some(crate::DesktopCommandNotice::Ready);
        Ok(true)
    }
}
