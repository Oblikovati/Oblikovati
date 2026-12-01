// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_gui::*;
use oblikovati_model::document_sketch::DocumentSketchId;
use oblikovati_model::sketch::{SketchConstraintId, SketchPlane};
impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> crate::HeadSketchWork for DesktopOwner<O, W, F, G, R, S>
{
    fn set_sketch_isolation_from_gui(&mut self, isolated: bool) -> Result<bool, String> {
        self.set_sketch_isolation(isolated)
    }
    fn sketch_tool_candidate(
        &mut self,
        pixel: [i32; 2],
        window: &dyn crate::HeadWindow,
    ) -> Result<Option<oblikovati_viewport::ViewportSketchHover>, String> {
        self.resolve_tool_candidate(pixel, window).map(|feedback| {
            feedback.and_then(|value| match value {
                oblikovati_viewport::ViewportSketchFeedback::Entities(hover) => Some(hover),
                oblikovati_viewport::ViewportSketchFeedback::Point { .. }
                | oblikovati_viewport::ViewportSketchFeedback::BlockMember { .. } => None,
            })
        })
    }
    fn sketch_tool_feedback(
        &mut self,
        pixel: [i32; 2],
        window: &dyn crate::HeadWindow,
    ) -> Result<Option<oblikovati_viewport::ViewportSketchFeedback>, String> {
        self.resolve_tool_candidate(pixel, window)
    }
    fn set_part_options_from_gui(
        &mut self,
        options: oblikovati_model::application_options::PartApplicationOptions,
    ) -> Result<bool, String> {
        let store = self.part_store.as_mut().ok_or_else(|| {
            format!("part options {options:?}: expected an application preference owner")
        })?;
        if store.part_options() == options {
            return Ok(false);
        }
        store.set_part_options(options)?;
        Ok(true)
    }
    fn accept_sketch_alias(
        &mut self,
        event: oblikovati_viewport::ViewportEvent,
    ) -> (bool, Option<oblikovati_gui::GuiShellAction>) {
        self.route_sketch_alias(event)
    }
    fn set_document_sketch_settings_from_gui(
        &mut self,
        document: u64,
        expected: &oblikovati_api::types::SketchSettings,
        settings: &oblikovati_api::types::SketchSettings,
    ) -> Result<bool, String> {
        if self.files.workspace().active_document() != Some(document) {
            return Err(format!(
                "sketch settings for document {document}: expected the active document"
            ));
        }
        let current = self
            .files
            .workspace()
            .session(document)
            .map_err(|error| error.to_string())?
            .snapshot()
            .effective_sketch_settings();
        if current != *expected {
            return Err(format!(
                "sketch settings {expected:?}: expected current settings {current:?}"
            ));
        }
        if current == *settings {
            return Ok(false);
        }
        oblikovati_api::client::Client::new(self.document_host())
            .documents()
            .set_sketch_settings(&oblikovati_api::wire::SetSketchSettingsArgs {
                document,
                settings: settings.clone(),
            })
            .map_err(|error| error.to_string())?;
        Ok(true)
    }
    fn set_sketch_options_from_gui(
        &mut self,
        options: oblikovati_model::application_options::SketchApplicationOptions,
    ) -> Result<bool, String> {
        self.change_sketch_options(options)?;
        Ok(true)
    }
    fn edit_dimension_value_from_gui(
        &mut self,
        value: &oblikovati_gui::GuiDimensionValue,
    ) -> Result<bool, String> {
        self.edit_dimension_value(value)
    }
    fn start_sketch_on_plane_from_gui(
        &mut self,
        plane: oblikovati_gui::GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        use oblikovati_model::feature::work_plane::WorkPlaneOrigin;
        let origin = match plane {
            oblikovati_gui::GuiOriginPlaneKind::Xy => WorkPlaneOrigin::XY,
            oblikovati_gui::GuiOriginPlaneKind::Xz => WorkPlaneOrigin::XZ,
            oblikovati_gui::GuiOriginPlaneKind::Yz => WorkPlaneOrigin::YZ,
        };
        self.start_automatic_sketch_on(
            oblikovati_model::document_sketch::SketchPlacement::OriginPlane(origin),
            plane.label(),
        )
    }
    fn start_sketch_on_work_plane_from_gui(
        &mut self,
        plane: oblikovati_model::feature::FeatureId,
    ) -> Result<bool, String> {
        self.start_automatic_sketch_on(
            oblikovati_model::document_sketch::SketchPlacement::WorkPlane(plane),
            &format!("work plane {plane:?}"),
        )
    }
    fn start_sketch_on_face_from_gui(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<bool, String> {
        self.start_sketch_on_face_line(document, line)
    }
    fn start_sketch_on_selected_face_from_gui(
        &mut self,
        document: u64,
        key: &str,
    ) -> Result<bool, String> {
        self.start_sketch_on_selected_face(document, key)
    }
    fn precise_point_from_gui(
        &mut self,
        point: &oblikovati_gui::GuiPrecisePoint,
    ) -> Result<bool, String> {
        DesktopOwner::precise_point_from_gui(self, point)
    }
    fn sketch_constraint_marks(&self) -> Vec<crate::HeadConstraintMark> {
        DesktopOwner::sketch_constraint_marks(self)
    }
    fn precise_triad_from_gui(
        &mut self,
        command: oblikovati_gui::GuiTriadCommand,
    ) -> Result<bool, String> {
        DesktopOwner::precise_triad_from_gui(self, command)
    }
    fn precise_triad_position(&self) -> Option<(oblikovati_model::sketch::SketchPlane, [f64; 2])> {
        DesktopOwner::precise_triad_position(self)
    }
    fn toggle_center_point_format_from_gui(&mut self) -> Result<bool, String> {
        DesktopOwner::toggle_center_point_format_from_gui(self)
    }
    fn delete_sketch_relation_from_gui(&mut self, id: u64) -> Result<bool, String> {
        self.delete_context_relation(id)
    }
    fn select_context_constraint_glyph(
        &mut self,
        token: u64,
        glyph: SketchConstraintId,
    ) -> Result<bool, String> {
        self.select_sketch_context_glyph(token, glyph)
    }
    fn hide_context_constraint_glyph(
        &mut self,
        token: u64,
        glyph: SketchConstraintId,
    ) -> Result<bool, String> {
        self.hide_sketch_context_glyph(token, glyph)
    }
    fn delete_context_constraint_glyph(
        &mut self,
        token: u64,
        glyph: SketchConstraintId,
    ) -> Result<bool, String> {
        self.delete_sketch_context_glyph(token, glyph)
    }
    fn dismiss_constraint_dialog(&mut self) -> Result<bool, String> {
        DesktopOwner::dismiss_constraint_dialog(self)
    }
    fn sketch_ellipse_axis_preview(&self) -> Option<(SketchPlane, [[f64; 2]; 2])> {
        DesktopOwner::sketch_ellipse_axis_preview(self)
    }
    fn set_context_constraint_glyphs(&mut self, token: u64, shown: bool) -> Result<bool, String> {
        self.set_sketch_context_glyphs(token, shown)
    }
    fn dismiss_sketch_context(&mut self, token: u64) -> Result<bool, String> {
        Ok(self.retire_sketch_context(token))
    }
    fn select_sketch_context_candidate(
        &mut self,
        token: u64,
        entity: oblikovati_model::sketch::SketchEntityId,
    ) -> Result<bool, String> {
        self.select_context_candidate(token, entity)
    }
    fn select_sketch_context_dimension(
        &mut self,
        token: u64,
        dimension: oblikovati_model::sketch::SketchConstraintId,
    ) -> Result<bool, String> {
        self.select_context_dimension(token, dimension)
    }
    fn set_center_point_from_gui(&mut self, point: u64, center: bool) -> Result<bool, String> {
        DesktopOwner::set_center_point_from_gui(self, point, center)
    }
    fn line_command_from_gui(&mut self, command: GuiLineCommand) -> Result<bool, String> {
        DesktopOwner::line_command_from_gui(self, command)
    }
    fn select_browser_sketch_from_gui(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
        toggle: bool,
    ) -> Result<bool, String> {
        self.select_browser_sketch(document, sketch, toggle)
    }
    fn set_sketch_line_style_from_gui(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
        style: &GuiSketchLineStyle,
    ) -> Result<bool, String> {
        self.set_sketch_line_style(document, sketch, style)
    }
    fn set_sketch_entity_format_from_gui(
        &mut self,
        patch: &GuiSketchEntityFormatPatch,
    ) -> Result<bool, String> {
        self.apply_gui_sketch_entity_format(patch)
    }
    fn set_sketch_visibility_from_gui(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
        visible: bool,
    ) -> Result<bool, String> {
        self.set_browser_sketch_visibility(document, sketch, visible)
    }
    fn edit_existing_sketch_from_gui(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<bool, String> {
        self.begin_sketch_edit(document, sketch)?;
        Ok(true)
    }
    fn sketch_dimension_annotations(&self) -> Result<crate::HeadDimensionAnnotations, String> {
        self.dimension_annotations()
    }
    fn dimension_tool_from_gui(
        &mut self,
        action: &oblikovati_gui::GuiDimensionAction,
    ) -> Result<bool, String> {
        self.apply_dimension_intent(action)
    }
    crate::work_sketch_geometry_format::sketch_geometry_format_owner_methods!();
    fn place_sketch_block_from_gui(&mut self, name: &str) -> Result<bool, String> {
        self.start_block_placement(name)
    }
    fn preview_sketch_pattern_from_gui(
        &mut self,
        request: Option<oblikovati_model::history::SketchRectangularPatternRequest>,
    ) -> Result<bool, String> {
        self.preview_gui_pattern(request)
    }
    fn create_sketch_pattern_from_gui(
        &mut self,
        request: oblikovati_model::history::SketchRectangularPatternRequest,
    ) -> Result<bool, String> {
        self.create_gui_pattern(request)
    }
    fn preview_sketch_pattern_edit_from_gui(
        &mut self,
        pattern: oblikovati_model::sketch::SketchEntityId,
        request: oblikovati_model::history::SketchRectangularPatternRequest,
    ) -> Result<bool, String> {
        self.preview_gui_pattern_edit(pattern, request)
    }
    fn edit_sketch_pattern_from_gui(
        &mut self,
        pattern: oblikovati_model::sketch::SketchEntityId,
        request: oblikovati_model::history::SketchRectangularPatternRequest,
    ) -> Result<bool, String> {
        self.edit_gui_pattern(pattern, request)
    }
    fn edit_sketch_text_at(
        &mut self,
        pixel: [i32; 2],
        window: &dyn crate::HeadWindow,
    ) -> Result<bool, String> {
        self.double_click_viewport_at(pixel, window)
    }
    fn sketch_text_from_gui(
        &mut self,
        action: oblikovati_gui::GuiSketchTextAction,
    ) -> Result<bool, String> {
        self.sketch_text_command(action)
    }
    fn sketch_geometry_text_from_gui(
        &mut self,
        action: oblikovati_gui::GuiSketchGeometryTextAction,
    ) -> Result<bool, String> {
        self.sketch_geometry_text_command(action)
    }
    fn sketch_move_from_gui(
        &mut self,
        action: oblikovati_gui::GuiSketchMoveAction,
    ) -> Result<bool, String> {
        self.sketch_move_command(action)
    }
    fn sketch_copy_from_gui(
        &mut self,
        action: oblikovati_gui::GuiSketchCopyAction,
    ) -> Result<bool, String> {
        self.sketch_copy_command(action)
    }
    fn sketch_rotate_from_gui(
        &mut self,
        action: oblikovati_gui::GuiSketchRotateAction,
    ) -> Result<bool, String> {
        self.sketch_rotate_command(action)
    }
    fn sketch_scale_from_gui(
        &mut self,
        action: oblikovati_gui::GuiSketchScaleAction,
    ) -> Result<bool, String> {
        self.sketch_scale_command(action)
    }
    fn sketch_stretch_from_gui(&mut self, action: GuiSketchStretchAction) -> Result<bool, String> {
        self.sketch_stretch_command(action)
    }
    fn set_prompt_mode_from_gui(
        &mut self,
        id: oblikovati_gui::GuiPromptId,
        mode: oblikovati_gui::GuiPromptMode,
    ) -> Result<bool, String> {
        self.set_prompt_mode_command(id, mode)
    }
    fn sketch_chamfer_from_gui(&mut self, action: GuiSketchChamferAction) -> Result<bool, String> {
        self.sketch_chamfer_command(action)
    }
    fn sketch_fillet_from_gui(
        &mut self,
        action: oblikovati_gui::GuiSketchFilletAction,
    ) -> Result<bool, String> {
        self.sketch_fillet_command(action)
    }
    fn sketch_polygon_from_gui(&mut self, action: GuiSketchPolygonAction) -> Result<bool, String> {
        self.sketch_polygon_command(action)
    }
    fn sketch_equation_curve_from_gui(
        &mut self,
        action: GuiSketchEquationCurveAction,
    ) -> Result<bool, String> {
        self.sketch_equation_curve_command(action)
    }
    fn dismiss_sketch_placement_failure(&mut self) -> Result<bool, String> {
        self.dismiss_sketch_placement_failure_command()
    }
    fn select_sketch_hud_field(&mut self, index: usize) -> Result<bool, String> {
        self.select_sketch_hud_field_command(index)
    }
    fn sketch_trim_from_gui(&mut self, action: GuiSketchTrimAction) -> Result<bool, String> {
        self.sketch_trim_command(action)
    }
    fn sketch_extend_from_gui(&mut self, action: GuiSketchExtendAction) -> Result<bool, String> {
        self.sketch_extend_command(action)
    }
    fn sketch_split_from_gui(&mut self, action: GuiSketchSplitAction) -> Result<bool, String> {
        self.sketch_split_command(action)
    }
    fn sketch_offset_from_gui(&mut self, action: GuiSketchOffsetAction) -> Result<bool, String> {
        self.sketch_offset_command(action)
    }
    fn sketch_project_geometry_from_gui(
        &mut self,
        action: GuiSketchProjectGeometryAction,
    ) -> Result<bool, String> {
        self.sketch_project_geometry_command(action)
    }
    fn sketch_mirror_from_gui(&mut self, action: GuiSketchMirrorAction) -> Result<bool, String> {
        self.sketch_mirror_command(action)
    }
    fn sketch_circ_pattern(&mut self, a: GuiSketchCircularPatternAction) -> Result<bool, String> {
        self.sketch_circular_pattern_command(a)
    }
    fn sketch_curvature_from_gui(&mut self, action: GuiCurvatureAction) -> Result<bool, String> {
        self.sketch_curvature_command(action)
    }
    fn sketch_spline_from_gui(&mut self, action: GuiSplineAction) -> Result<bool, String> {
        self.sketch_spline_command(action)
    }
    fn delete_sketch_selection_from_gui(&mut self) -> Result<bool, String> {
        self.delete_gui_sketch_selection()
    }
    fn create_sketch_block_from_gui(&mut self, name: &str) -> Result<bool, String> {
        self.create_selected_sketch_block(name)
    }
    fn explode_sketch_block_from_gui(
        &mut self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        instance: oblikovati_model::sketch::SketchEntityId,
    ) -> Result<bool, String> {
        self.explode_browser_sketch_block(document, sketch, instance)
    }
    fn explode_sketch_context_from_gui(
        &mut self,
        token: u64,
        instance: oblikovati_model::sketch::SketchEntityId,
    ) -> Result<bool, String> {
        self.explode_context_sketch_block(token, instance)
    }
    fn constrain_sketch_from_gui(
        &mut self,
        choice: oblikovati_gui::GuiSketchConstraint,
    ) -> Result<bool, String> {
        let started = self.start_geometric_tool(choice)?;
        if started {
            self.sketch_memory.repeat_command =
                Some(oblikovati_gui::GuiSketchRepeat::Constraint(choice));
        }
        Ok(started)
    }
    fn place_sketch_tool_from_gui(&mut self, tool: GuiSketchTool) -> Result<bool, String> {
        let (document, sketch) = match self.active_sketch_edit() {
            Some(edit) => (edit.document, edit.sketch),
            None => self.gui_command_snapshot()?.placement_sketch_entry().ok_or_else(|| {
                format!("{tool:?}: expected an active sketch edit or one existing sketch in the active part")
            })?,
        };
        match tool {
            GuiSketchTool::Fillet => self.start_sketch_fillet(document, sketch)?,
            GuiSketchTool::Chamfer => self.start_sketch_chamfer(document, sketch)?,
            GuiSketchTool::BridgeCurve => self.start_sketch_bridge_curve(document, sketch)?,
            GuiSketchTool::Text => self.start_sketch_text(document, sketch)?,
            GuiSketchTool::GeometryText => self.start_sketch_geometry_text(document, sketch)?,
            GuiSketchTool::Polygon => self.start_sketch_polygon(document, sketch)?,
            GuiSketchTool::EquationCurve => self.start_sketch_equation_curve(document, sketch)?,
            _ => {
                let ws = self.files.workspace();
                let s = ws.session(document).map_err(|c| c.to_string())?;
                let scale = s.snapshot().parameters.units().working_scale();
                self.start_sketch_placement(document, sketch, gui_placement_tool(tool, scale)?)?;
            }
        }
        self.remember_circle_tool(tool);
        self.sketch_memory.repeat_command = Some(GuiSketchRepeat::Placement(tool));
        Ok(true)
    }
    fn edit_sketch_from_gui(&mut self, start: bool) -> Result<bool, String> {
        if start {
            self.start_sketch_on_plane_from_gui(GuiOriginPlaneKind::Xy)
        } else {
            self.finish_editing_block_or_sketch()
        }
    }
    fn decline_sketch_edit(&mut self, cause: String) -> Result<(), String> {
        if let Some((document, _, _)) = self.sketch_edit.as_ref() {
            self.clear_sketch_isolation(*document)?;
        }
        self.sketch_edit = None;
        self.retire_sketch_tool()?;
        self.command_notice = Some(DesktopCommandNotice::SketchEditFailed { cause });
        Ok(())
    }
    fn sketch_edit(&self) -> Option<crate::HeadSketchEdit> {
        self.active_sketch_edit()
    }
    fn sketch_preview(&self) -> Option<oblikovati_viewport::ViewportSketchPreview> {
        self.build_sketch_preview()
    }
    fn take_sketch_scene(&mut self) -> Result<Option<crate::HeadSketchSceneUpdate>, String> {
        let sweep = self.sweep_profile_pick_sketch();
        let opened = self.sketch_opened_while_hidden().or(sweep);
        let active = self.active_sketch_edit().map(|e| e.sketch).or(sweep);
        let curvature = self.curvature_scene();
        let (f, p) = (&mut self.files, &mut self.part_scenes);
        self.sketch_scenes.refresh(f, p, opened, active, curvature)
    }
    fn set_sketch_overlays(&mut self, visible: bool) -> bool {
        self.sketch_scenes.set_overlays_visible(visible)
    }
    fn sketch_acad_import_from_gui(
        &mut self,
        action: oblikovati_gui::GuiSketchAcadImportAction,
    ) -> Result<bool, String> {
        DesktopOwner::sketch_acad_import_from_gui(self, action)
    }
}
