// SPDX-License-Identifier: GPL-2.0-only
// Keep sketch commands on the same owner through service wrappers.
macro_rules! forward_owner_sketch_work {
    ($owner:ident) => {
        fn set_part_options_from_gui(
            &mut self,
            options: oblikovati_model::application_options::PartApplicationOptions,
        ) -> Result<bool, String> {
            self.$owner.set_part_options_from_gui(options)
        }
        fn accept_sketch_alias(
            &mut self,
            event: oblikovati_viewport::ViewportEvent,
        ) -> (bool, Option<oblikovati_gui::GuiShellAction>) {
            self.$owner.accept_sketch_alias(event)
        }
        fn set_document_sketch_settings_from_gui(
            &mut self,
            document: u64,
            expected: &oblikovati_api::types::SketchSettings,
            settings: &oblikovati_api::types::SketchSettings,
        ) -> Result<bool, String> {
            self.$owner
                .set_document_sketch_settings_from_gui(document, expected, settings)
        }
        fn set_sketch_options_from_gui(
            &mut self,
            options: oblikovati_model::application_options::SketchApplicationOptions,
        ) -> Result<bool, String> {
            self.$owner.set_sketch_options_from_gui(options)
        }
        fn edit_dimension_value_from_gui(
            &mut self,
            value: &oblikovati_gui::GuiDimensionValue,
        ) -> Result<bool, String> {
            self.$owner.edit_dimension_value_from_gui(value)
        }
        fn start_sketch_on_plane_from_gui(
            &mut self,
            plane: oblikovati_gui::GuiOriginPlaneKind,
        ) -> Result<bool, String> {
            self.$owner.start_sketch_on_plane_from_gui(plane)
        }
        fn start_sketch_on_work_plane_from_gui(
            &mut self,
            plane: oblikovati_model::feature::FeatureId,
        ) -> Result<bool, String> {
            self.$owner.start_sketch_on_work_plane_from_gui(plane)
        }
        fn precise_point_from_gui(
            &mut self,
            point: &oblikovati_gui::GuiPrecisePoint,
        ) -> Result<bool, String> {
            self.$owner.precise_point_from_gui(point)
        }
        fn sketch_constraint_marks(&self) -> Vec<$crate::HeadConstraintMark> {
            self.$owner.sketch_constraint_marks()
        }
        fn precise_triad_from_gui(
            &mut self,
            command: oblikovati_gui::GuiTriadCommand,
        ) -> Result<bool, String> {
            self.$owner.precise_triad_from_gui(command)
        }
        fn precise_triad_position(
            &self,
        ) -> Option<(oblikovati_model::sketch::SketchPlane, [f64; 2])> {
            self.$owner.precise_triad_position()
        }
        fn toggle_center_point_format_from_gui(&mut self) -> Result<bool, String> {
            self.$owner.toggle_center_point_format_from_gui()
        }
        fn set_center_point_from_gui(&mut self, point: u64, center: bool) -> Result<bool, String> {
            self.$owner.set_center_point_from_gui(point, center)
        }
        fn line_command_from_gui(
            &mut self,
            command: oblikovati_gui::GuiLineCommand,
        ) -> Result<bool, String> {
            self.$owner.line_command_from_gui(command)
        }
        fn set_sketch_isolation_from_gui(&mut self, isolated: bool) -> Result<bool, String> {
            self.$owner.set_sketch_isolation_from_gui(isolated)
        }
        fn select_browser_sketch_from_gui(
            &mut self,
            document: u64,
            sketch: oblikovati_model::document_sketch::DocumentSketchId,
            toggle: bool,
        ) -> Result<bool, String> {
            self.$owner
                .select_browser_sketch_from_gui(document, sketch, toggle)
        }
        fn place_sketch_block_from_gui(&mut self, name: &str) -> Result<bool, String> {
            self.$owner.place_sketch_block_from_gui(name)
        }
        fn sketch_block_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiSketchBlockAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_block_from_gui(action)
        }
        fn sketch_image_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchImageAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_image_from_gui(action)
        }
        fn explode_sketch_block_from_gui(
            &mut self,
            document: u64,
            sketch: oblikovati_model::document_sketch::DocumentSketchId,
            instance: oblikovati_model::sketch::SketchEntityId,
        ) -> Result<bool, String> {
            self.$owner
                .explode_sketch_block_from_gui(document, sketch, instance)
        }
        fn explode_sketch_context_from_gui(
            &mut self,
            token: u64,
            instance: oblikovati_model::sketch::SketchEntityId,
        ) -> Result<bool, String> {
            self.$owner.explode_sketch_context_from_gui(token, instance)
        }
        fn set_sketch_line_style_from_gui(
            &mut self,
            document: u64,
            sketch: oblikovati_model::document_sketch::DocumentSketchId,
            style: &oblikovati_gui::GuiSketchLineStyle,
        ) -> Result<bool, String> {
            self.$owner
                .set_sketch_line_style_from_gui(document, sketch, style)
        }
        fn set_sketch_entity_format_from_gui(
            &mut self,
            patch: &oblikovati_gui::GuiSketchEntityFormatPatch,
        ) -> Result<bool, String> {
            self.$owner.set_sketch_entity_format_from_gui(patch)
        }
        fn start_sketch_on_face_from_gui(
            &mut self,
            document: u64,
            line: [[f64; 3]; 2],
        ) -> Result<bool, String> {
            self.$owner.start_sketch_on_face_from_gui(document, line)
        }
        fn start_sketch_on_selected_face_from_gui(
            &mut self,
            document: u64,
            key: &str,
        ) -> Result<bool, String> {
            self.$owner
                .start_sketch_on_selected_face_from_gui(document, key)
        }
        fn set_sketch_visibility_from_gui(
            &mut self,
            document: u64,
            sketch: oblikovati_model::document_sketch::DocumentSketchId,
            visible: bool,
        ) -> Result<bool, String> {
            self.$owner
                .set_sketch_visibility_from_gui(document, sketch, visible)
        }
        fn edit_existing_sketch_from_gui(
            &mut self,
            document: u64,
            sketch: oblikovati_model::document_sketch::DocumentSketchId,
        ) -> Result<bool, String> {
            self.$owner.edit_existing_sketch_from_gui(document, sketch)
        }
        fn edit_sketch_from_gui(&mut self, start: bool) -> Result<bool, String> {
            self.$owner.edit_sketch_from_gui(start)
        }
        fn toggle_sketch_format_from_gui(
            &mut self,
            format: oblikovati_model::sketch::SketchCurveFormat,
        ) -> Result<bool, String> {
            self.$owner.toggle_sketch_format_from_gui(format)
        }
        fn apply_sketch_geometry_format_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiSketchGeometryFormatAction,
        ) -> Result<bool, String> {
            self.$owner.apply_sketch_geometry_format_from_gui(action)
        }
        fn sketch_points_import_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiSketchPointsImportAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_points_import_from_gui(action)
        }
        fn delete_sketch_relation_from_gui(&mut self, id: u64) -> Result<bool, String> {
            self.$owner.delete_sketch_relation_from_gui(id)
        }
        fn select_context_constraint_glyph(
            &mut self,
            token: u64,
            glyph: oblikovati_model::sketch::SketchConstraintId,
        ) -> Result<bool, String> {
            self.$owner.select_context_constraint_glyph(token, glyph)
        }
        fn hide_context_constraint_glyph(
            &mut self,
            token: u64,
            glyph: oblikovati_model::sketch::SketchConstraintId,
        ) -> Result<bool, String> {
            self.$owner.hide_context_constraint_glyph(token, glyph)
        }
        fn delete_context_constraint_glyph(
            &mut self,
            token: u64,
            glyph: oblikovati_model::sketch::SketchConstraintId,
        ) -> Result<bool, String> {
            self.$owner.delete_context_constraint_glyph(token, glyph)
        }
        fn dismiss_constraint_dialog(&mut self) -> Result<bool, String> {
            self.$owner.dismiss_constraint_dialog()
        }
        fn sketch_ellipse_axis_preview(
            &self,
        ) -> Option<(oblikovati_model::sketch::SketchPlane, [[f64; 2]; 2])> {
            self.$owner.sketch_ellipse_axis_preview()
        }
        fn set_context_constraint_glyphs(
            &mut self,
            token: u64,
            shown: bool,
        ) -> Result<bool, String> {
            self.$owner.set_context_constraint_glyphs(token, shown)
        }
        fn dismiss_sketch_context(&mut self, token: u64) -> Result<bool, String> {
            self.$owner.dismiss_sketch_context(token)
        }
        fn select_sketch_context_candidate(
            &mut self,
            token: u64,
            entity: oblikovati_model::sketch::SketchEntityId,
        ) -> Result<bool, String> {
            self.$owner.select_sketch_context_candidate(token, entity)
        }
        fn select_sketch_context_dimension(
            &mut self,
            token: u64,
            dimension: oblikovati_model::sketch::SketchConstraintId,
        ) -> Result<bool, String> {
            self.$owner
                .select_sketch_context_dimension(token, dimension)
        }
        fn preview_sketch_pattern_from_gui(
            &mut self,
            request: Option<oblikovati_model::history::SketchRectangularPatternRequest>,
        ) -> Result<bool, String> {
            self.$owner.preview_sketch_pattern_from_gui(request)
        }
        fn sketch_pattern_pick_mode_from_gui(
            &mut self,
            mode: Option<oblikovati_gui::GuiSketchPatternPickMode>,
        ) -> Result<bool, String> {
            self.$owner.sketch_pattern_pick_mode_from_gui(mode)
        }
        fn projected_sketch_pattern_overlay(
            &self,
            window: &dyn crate::HeadWindow,
        ) -> oblikovati_gui::GuiSketchPatternOverlay {
            self.$owner.projected_sketch_pattern_overlay(window)
        }
        fn create_sketch_pattern_from_gui(
            &mut self,
            request: oblikovati_model::history::SketchRectangularPatternRequest,
        ) -> Result<bool, String> {
            self.$owner.create_sketch_pattern_from_gui(request)
        }
        fn preview_sketch_pattern_edit_from_gui(
            &mut self,
            pattern: oblikovati_model::sketch::SketchEntityId,
            request: oblikovati_model::history::SketchRectangularPatternRequest,
        ) -> Result<bool, String> {
            self.$owner
                .preview_sketch_pattern_edit_from_gui(pattern, request)
        }
        fn edit_sketch_pattern_from_gui(
            &mut self,
            pattern: oblikovati_model::sketch::SketchEntityId,
            request: oblikovati_model::history::SketchRectangularPatternRequest,
        ) -> Result<bool, String> {
            self.$owner.edit_sketch_pattern_from_gui(pattern, request)
        }
        fn edit_sketch_text_at(
            &mut self,
            pixel: [i32; 2],
            window: &dyn crate::HeadWindow,
        ) -> Result<bool, String> {
            self.$owner.edit_sketch_text_at(pixel, window)
        }
        fn sketch_text_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchTextAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_text_from_gui(action)
        }
        fn sketch_geometry_text_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchGeometryTextAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_geometry_text_from_gui(action)
        }
        fn sketch_move_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchMoveAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_move_from_gui(action)
        }
        fn sketch_copy_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchCopyAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_copy_from_gui(action)
        }
        fn sketch_rotate_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchRotateAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_rotate_from_gui(action)
        }
        fn sketch_scale_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchScaleAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_scale_from_gui(action)
        }
        fn sketch_stretch_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchStretchAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_stretch_from_gui(action)
        }
        fn set_prompt_mode_from_gui(
            &mut self,
            id: oblikovati_gui::GuiPromptId,
            mode: oblikovati_gui::GuiPromptMode,
        ) -> Result<bool, String> {
            self.$owner.set_prompt_mode_from_gui(id, mode)
        }
        fn sketch_chamfer_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchChamferAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_chamfer_from_gui(action)
        }
        fn sketch_fillet_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchFilletAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_fillet_from_gui(action)
        }
        fn sketch_polygon_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchPolygonAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_polygon_from_gui(action)
        }
        fn sketch_equation_curve_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchEquationCurveAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_equation_curve_from_gui(action)
        }
        fn dismiss_sketch_placement_failure(&mut self) -> Result<bool, String> {
            self.$owner.dismiss_sketch_placement_failure()
        }
        fn select_sketch_hud_field(&mut self, index: usize) -> Result<bool, String> {
            self.$owner.select_sketch_hud_field(index)
        }
        fn sketch_trim_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchTrimAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_trim_from_gui(action)
        }
        fn sketch_extend_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchExtendAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_extend_from_gui(action)
        }
        fn sketch_split_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchSplitAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_split_from_gui(action)
        }
        fn sketch_offset_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchOffsetAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_offset_from_gui(action)
        }
        fn sketch_project_geometry_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchProjectGeometryAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_project_geometry_from_gui(action)
        }
        fn sketch_mirror_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchMirrorAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_mirror_from_gui(action)
        }
        fn sketch_circ_pattern(
            &mut self,
            action: oblikovati_gui::GuiSketchCircularPatternAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_circ_pattern(action)
        }
        fn delete_sketch_selection_from_gui(&mut self) -> Result<bool, String> {
            self.$owner.delete_sketch_selection_from_gui()
        }
        fn sketch_curvature_from_gui(
            &mut self,
            action: oblikovati_gui::GuiCurvatureAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_curvature_from_gui(action)
        }
        fn sketch_spline_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSplineAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_spline_from_gui(action)
        }
        fn create_sketch_block_from_gui(&mut self, name: &str) -> Result<bool, String> {
            self.$owner.create_sketch_block_from_gui(name)
        }
        fn place_sketch_tool_from_gui(
            &mut self,
            tool: oblikovati_gui::GuiSketchTool,
        ) -> Result<bool, String> {
            self.$owner.place_sketch_tool_from_gui(tool)
        }
        fn sketch_dimension_annotations(&self) -> Result<$crate::HeadDimensionAnnotations, String> {
            self.$owner.sketch_dimension_annotations()
        }
        fn dimension_tool_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiDimensionAction,
        ) -> Result<bool, String> {
            self.$owner.dimension_tool_from_gui(action)
        }
        fn constrain_sketch_from_gui(
            &mut self,
            choice: oblikovati_gui::GuiSketchConstraint,
        ) -> Result<bool, String> {
            self.$owner.constrain_sketch_from_gui(choice)
        }
        fn decline_sketch_edit(&mut self, cause: String) -> Result<(), String> {
            self.$owner.decline_sketch_edit(cause)
        }
        fn sketch_edit(&self) -> Option<$crate::HeadSketchEdit> {
            self.$owner.sketch_edit()
        }
        fn sketch_preview(
            &self,
        ) -> Option<oblikovati_model::sketch_presentation::ViewportSketchPreview> {
            self.$owner.sketch_preview()
        }
        fn take_sketch_scene(&mut self) -> Result<Option<$crate::HeadSketchSceneUpdate>, String> {
            self.$owner.take_sketch_scene()
        }
        fn set_sketch_overlays(&mut self, visible: bool) -> bool {
            self.$owner.set_sketch_overlays(visible)
        }
        fn sketch_acad_import_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSketchAcadImportAction,
        ) -> Result<bool, String> {
            self.$owner.sketch_acad_import_from_gui(action)
        }
    };
}
pub(crate) use forward_owner_sketch_work;
