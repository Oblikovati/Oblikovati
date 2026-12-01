// SPDX-License-Identifier: GPL-2.0-only
//! Sketch editing services called by the desktop frame loop.
use oblikovati_gui::*;
/// Route sketch editing to its owner; example: `work.edit_sketch_from_gui(true)?`.
pub trait HeadSketchWork {
    /// Change the active sketch's surrounding model display; example: `work.set_sketch_isolation_from_gui(true)?`.
    fn set_sketch_isolation_from_gui(&mut self, isolated: bool) -> Result<bool, String> {
        missing_sketch_owner(&format!("sketch isolation {isolated}"))
    }
    /// Resolve a tool-eligible sketch candidate at the pointer; example: `work.sketch_tool_candidate(pixel, window)?`.
    fn sketch_tool_candidate(
        &mut self,
        _: [i32; 2],
        _: &dyn crate::HeadWindow,
    ) -> Result<Option<oblikovati_viewport::ViewportSketchHover>, String> {
        Ok(None)
    }
    /// Resolve authored or derived pointer feedback; example: `work.sketch_tool_feedback(pixel, window)?`.
    fn sketch_tool_feedback(
        &mut self,
        pixel: [i32; 2],
        window: &dyn crate::HeadWindow,
    ) -> Result<Option<oblikovati_viewport::ViewportSketchFeedback>, String> {
        self.sketch_tool_candidate(pixel, window)
            .map(|candidate| candidate.map(oblikovati_viewport::ViewportSketchFeedback::Entities))
    }
    /// Save accepted Part options; example: `work.set_part_options_from_gui(options)`.
    fn set_part_options_from_gui(
        &mut self,
        options: oblikovati_model::application_options::PartApplicationOptions,
    ) -> Result<bool, String> {
        Err(format!(
            "part options {options:?}: expected an application preference owner"
        ))
    }
    /// Consume an alias input after the GUI releases it; example: `work.accept_sketch_alias(event)`.
    fn accept_sketch_alias(
        &mut self,
        _: oblikovati_viewport::ViewportEvent,
    ) -> (bool, Option<oblikovati_gui::GuiShellAction>) {
        (false, None)
    }
    /// Start repeated block placement; example: `work.place_sketch_block_from_gui("Rib")?`.
    fn place_sketch_block_from_gui(&mut self, name: &str) -> Result<bool, String> {
        Err(format!(
            "block {name:?}: expected an active sketch placement owner"
        ))
    }
    /// Group the selected sketch geometry; example: `work.create_sketch_block_from_gui("Block1")?`.
    fn create_sketch_block_from_gui(&mut self, name: &str) -> Result<bool, String> {
        Err(format!(
            "block name {name:?}: expected an active sketch owner"
        ))
    }
    /// Explode a selected browser placement; example: `work.explode_sketch_block_from_gui(document, sketch, instance)`.
    fn explode_sketch_block_from_gui(
        &mut self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        instance: oblikovati_model::sketch::SketchEntityId,
    ) -> Result<bool, String> {
        Err(format!(
            "block instance {instance:?} in sketch {sketch:?} of document {document}: expected an active sketch owner"
        ))
    }
    /// Explode the block offered by a current canvas context; example: `work.explode_sketch_context_from_gui(token, instance)`.
    fn explode_sketch_context_from_gui(
        &mut self,
        token: u64,
        instance: oblikovati_model::sketch::SketchEntityId,
    ) -> Result<bool, String> {
        Err(format!(
            "block context {token}, instance {instance:?}: expected an active sketch owner"
        ))
    }
    /// Apply a document sketch settings draft; example: `work.set_document_sketch_settings_from_gui(id, &old, &settings)?`.
    fn set_document_sketch_settings_from_gui(
        &mut self,
        document: u64,
        expected: &oblikovati_api::types::SketchSettings,
        settings: &oblikovati_api::types::SketchSettings,
    ) -> Result<bool, String> {
        Err(format!(
            "sketch settings {settings:?}, prior {expected:?}, for document {document}: expected a document owner"
        ))
    }
    /// Save the sketch options; example: `work.set_sketch_options_from_gui(options)`.
    fn set_sketch_options_from_gui(
        &mut self,
        options: oblikovati_model::application_options::SketchApplicationOptions,
    ) -> Result<bool, String> {
        Err(format!(
            "sketch options {options:?}: expected an application preference owner"
        ))
    }
    /// Accept a dimension's new value; example: `work.edit_dimension_value_from_gui(&value)`.
    fn edit_dimension_value_from_gui(
        &mut self,
        value: &oblikovati_gui::GuiDimensionValue,
    ) -> Result<bool, String> {
        Err(format!(
            "dimension value {value:?}: expected a document with an edited sketch"
        ))
    }
    /// Start a sketch on an origin plane; example: `work.start_sketch_on_plane_from_gui(plane)`.
    fn start_sketch_on_plane_from_gui(
        &mut self,
        plane: oblikovati_gui::GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        Err(format!(
            "{}: expected a document owner with sketches",
            plane.label()
        ))
    }
    /// Start on an authored work plane; example: `work.start_sketch_on_work_plane_from_gui(id)`.
    fn start_sketch_on_work_plane_from_gui(
        &mut self,
        plane: oblikovati_model::feature::FeatureId,
    ) -> Result<bool, String> {
        Err(format!(
            "work plane {plane:?}: expected a document owner with sketches"
        ))
    }
    /// Start on the face under a view ray, or return false when it hits nothing.
    /// Example: `work.start_sketch_on_face_from_gui(document, window.view_line(pixel)?)?`.
    fn start_sketch_on_face_from_gui(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<bool, String> {
        Err(format!(
            "document {document}, face ray {line:?}: expected a sketch support owner"
        ))
    }
    /// Start a sketch on the exact selected named face; example: `work.start_sketch_on_selected_face_from_gui(document, &key)?`.
    fn start_sketch_on_selected_face_from_gui(
        &mut self,
        document: u64,
        key: &str,
    ) -> Result<bool, String> {
        Err(format!(
            "document {document}, face {key:?}: expected a selected face sketch owner"
        ))
    }
    /// Place the running command's next point exactly; example: `work.precise_point_from_gui(&point)`.
    fn precise_point_from_gui(
        &mut self,
        point: &oblikovati_gui::GuiPrecisePoint,
    ) -> Result<bool, String> {
        Err(format!(
            "precise point {point:?}: expected a document owner"
        ))
    }
    /// Move or reset the toolbar's triad; example: `work.precise_triad_from_gui(command)`.
    fn precise_triad_from_gui(
        &mut self,
        command: oblikovati_gui::GuiTriadCommand,
    ) -> Result<bool, String> {
        Err(format!("triad {command:?}: expected a document owner"))
    }
    /// Where the toolbar's triad sits; example: `work.precise_triad_position()`.
    fn precise_triad_position(&self) -> Option<(oblikovati_model::sketch::SketchPlane, [f64; 2])> {
        None
    }
    /// Change what new points are; example: `work.toggle_center_point_format_from_gui()`.
    fn toggle_center_point_format_from_gui(&mut self) -> Result<bool, String> {
        Err("center point format: expected a document owner".into())
    }
    /// Change one point's role; example: `work.set_center_point_from_gui(point, true)`.
    fn set_center_point_from_gui(&mut self, point: u64, center: bool) -> Result<bool, String> {
        Err(format!(
            "point {point} center {center}: expected a document owner"
        ))
    }
    /// Delete one context relation; example: `work.delete_sketch_relation_from_gui(1)?`.
    fn delete_sketch_relation_from_gui(&mut self, id: u64) -> Result<bool, String> {
        Err(format!(
            "sketch relation {id}: expected an active sketch owner"
        ))
    }
    /// Select an offered relation; example: `work.select_context_constraint_glyph(token, id)?`.
    fn select_context_constraint_glyph(
        &mut self,
        token: u64,
        glyph: oblikovati_model::sketch::SketchConstraintId,
    ) -> Result<bool, String> {
        Err(format!(
            "sketch glyph {glyph:?}, context {token}: expected an active sketch owner"
        ))
    }
    /// Hide the glyph captured by a current context; example: `work.hide_context_constraint_glyph(token, id)?`.
    fn hide_context_constraint_glyph(
        &mut self,
        token: u64,
        glyph: oblikovati_model::sketch::SketchConstraintId,
    ) -> Result<bool, String> {
        Err(format!(
            "sketch glyph {glyph:?}, context {token}: expected an active sketch owner"
        ))
    }
    /// Delete one glyph's constraint from a current context; example: `work.delete_context_constraint_glyph(token, id)?`.
    fn delete_context_constraint_glyph(
        &mut self,
        token: u64,
        glyph: oblikovati_model::sketch::SketchConstraintId,
    ) -> Result<bool, String> {
        Err(format!(
            "sketch glyph {glyph:?}, context {token}: expected an active sketch owner"
        ))
    }
    /// Dismiss the Create Constraint warning modal; example: `work.dismiss_constraint_dialog()?`.
    fn dismiss_constraint_dialog(&mut self) -> Result<bool, String> {
        Ok(false)
    }
    /// Major-axis endpoints of a hovered ellipse during alignment; example: `work.sketch_ellipse_axis_preview()`.
    fn sketch_ellipse_axis_preview(
        &self,
    ) -> Option<(oblikovati_model::sketch::SketchPlane, [[f64; 2]; 2])> {
        None
    }
    /// Show or hide every glyph from a current context; example: `work.set_context_constraint_glyphs(token, true)?`.
    fn set_context_constraint_glyphs(&mut self, token: u64, shown: bool) -> Result<bool, String> {
        Err(format!(
            "sketch glyphs shown {shown}, context {token}: expected an active sketch owner"
        ))
    }
    /// Retire a dismissed context; example: `work.dismiss_sketch_context(1)?`.
    fn dismiss_sketch_context(&mut self, token: u64) -> Result<bool, String> {
        Err(format!(
            "sketch context {token}: expected an active sketch owner"
        ))
    }
    /// Select a current context candidate; example: `work.select_sketch_context_candidate(token, entity)?`.
    fn select_sketch_context_candidate(
        &mut self,
        token: u64,
        entity: oblikovati_model::sketch::SketchEntityId,
    ) -> Result<bool, String> {
        Err(format!(
            "sketch context {token}, entity {entity:?}: expected an active sketch owner"
        ))
    }
    /// Select a current context dimension candidate; example: `work.select_sketch_context_dimension(token, id)?`.
    fn select_sketch_context_dimension(
        &mut self,
        token: u64,
        dimension: oblikovati_model::sketch::SketchConstraintId,
    ) -> Result<bool, String> {
        Err(format!(
            "sketch context {token}, dimension {dimension:?}: expected an active sketch owner"
        ))
    }
    /// The edited sketch's shown relation marks; example: `work.sketch_constraint_marks()`.
    fn sketch_constraint_marks(&self) -> Vec<crate::HeadConstraintMark> {
        Vec::new()
    }
    /// Apply one active Line menu choice; example: `work.line_command_from_gui(command)`.
    fn line_command_from_gui(
        &mut self,
        command: oblikovati_gui::GuiLineCommand,
    ) -> Result<bool, String> {
        Err(format!(
            "Line command {command:?}: expected a running Line command"
        ))
    }
    /// Select a checked browser row without starting an edit.
    /// Example: `work.select_browser_sketch_from_gui(document, sketch, false)?`.
    fn select_browser_sketch_from_gui(
        &mut self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        _toggle: bool,
    ) -> Result<bool, String> {
        Err(format!(
            "browser sketch {sketch:?}, document {document}: expected a selection owner"
        ))
    }
    /// Change how a sketch's lines are drawn; example: from Geometry Properties.
    fn set_sketch_line_style_from_gui(
        &mut self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        _: &oblikovati_gui::GuiSketchLineStyle,
    ) -> Result<bool, String> {
        Err(format!(
            "sketch {sketch:?}, document {document}: expected a sketch style owner"
        ))
    }
    /// Change stored sketch visibility; example: `work.set_sketch_visibility_from_gui(document, sketch, false)?`.
    fn set_sketch_visibility_from_gui(
        &mut self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        _visible: bool,
    ) -> Result<bool, String> {
        Err(format!(
            "browser sketch {sketch:?}, document {document}: expected a visibility owner"
        ))
    }
    /// Activate a stable sketch selected in the model browser.
    /// Example: `work.edit_existing_sketch_from_gui(document, sketch)?` after a double-click.
    fn edit_existing_sketch_from_gui(
        &mut self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
    ) -> Result<bool, String> {
        Err(format!(
            "browser sketch {sketch:?}, document {document}: expected an owner with sketch edit support"
        ))
    }
    /// Convert selected curves or arm a creation mode; example: `work.toggle_sketch_format_from_gui(SketchCurveFormat::Construction)?`.
    fn toggle_sketch_format_from_gui(
        &mut self,
        format: oblikovati_model::sketch::SketchCurveFormat,
    ) -> Result<bool, String> {
        Err(format!(
            "Format {format:?}: expected a document editor owner"
        ))
    }
    /// Preview a rectangular sketch pattern; example: `work.preview_sketch_pattern_from_gui(None)?`.
    fn preview_sketch_pattern_from_gui(
        &mut self,
        request: Option<oblikovati_model::history::SketchRectangularPatternRequest>,
    ) -> Result<bool, String> {
        Err(format!(
            "pattern preview {request:?}: expected an active sketch owner"
        ))
    }
    /// Create a rectangular sketch pattern; example: `work.create_sketch_pattern_from_gui(request)?`.
    fn create_sketch_pattern_from_gui(
        &mut self,
        request: oblikovati_model::history::SketchRectangularPatternRequest,
    ) -> Result<bool, String> {
        Err(format!(
            "pattern {request:?}: expected an active sketch owner"
        ))
    }
    /// Preview a recorded pattern edit; example: `work.preview_sketch_pattern_edit_from_gui(pattern, request)?`.
    fn preview_sketch_pattern_edit_from_gui(
        &mut self,
        pattern: oblikovati_model::sketch::SketchEntityId,
        request: oblikovati_model::history::SketchRectangularPatternRequest,
    ) -> Result<bool, String> {
        Err(format!(
            "pattern {pattern:?} preview {request:?}: expected an active sketch owner"
        ))
    }
    /// Edit a recorded pattern; example: `work.edit_sketch_pattern_from_gui(pattern, request)?`.
    fn edit_sketch_pattern_from_gui(
        &mut self,
        pattern: oblikovati_model::sketch::SketchEntityId,
        request: oblikovati_model::history::SketchRectangularPatternRequest,
    ) -> Result<bool, String> {
        Err(format!(
            "pattern {pattern:?} edit {request:?}: expected an active sketch owner"
        ))
    }
    /// Start or finish the sketch Move tool; example: `work.sketch_move_from_gui(action)?`.
    fn sketch_move_from_gui(&mut self, action: GuiSketchMoveAction) -> Result<bool, String> {
        Err(format!(
            "sketch move {action:?}: expected an active sketch owner"
        ))
    }
    /// Start or finish the sketch Copy tool; example: `work.sketch_copy_from_gui(action)?`.
    fn sketch_copy_from_gui(&mut self, action: GuiSketchCopyAction) -> Result<bool, String> {
        Err(format!(
            "sketch copy {action:?}: expected an active sketch owner"
        ))
    }
    /// Start or finish the sketch Rotate tool; example: `work.sketch_rotate_from_gui(action)?`.
    fn sketch_rotate_from_gui(&mut self, action: GuiSketchRotateAction) -> Result<bool, String> {
        Err(format!(
            "sketch rotate {action:?}: expected an active sketch owner"
        ))
    }
    /// Start or finish the sketch Scale tool; example: `work.sketch_scale_from_gui(action)?`.
    fn sketch_scale_from_gui(&mut self, action: GuiSketchScaleAction) -> Result<bool, String> {
        Err(format!(
            "sketch scale {action:?}: expected an active sketch owner"
        ))
    }
    /// Start or finish the sketch Stretch tool; example: `work.sketch_stretch_from_gui(action)?`.
    fn sketch_stretch_from_gui(&mut self, action: GuiSketchStretchAction) -> Result<bool, String> {
        Err(format!(
            "sketch stretch {action:?}: expected an active sketch owner"
        ))
    }
    /// Update an Application Options prompt mode; example: `work.set_prompt_mode_from_gui(id, mode)?`.
    fn set_prompt_mode_from_gui(
        &mut self,
        id: GuiPromptId,
        mode: GuiPromptMode,
    ) -> Result<bool, String> {
        missing_sketch_owner(&format!("prompt mode {id:?} {mode:?}"))
    }
    /// Update or finish the 2D Sketch Chamfer tool; example: `work.sketch_chamfer_from_gui(action)?`.
    fn sketch_chamfer_from_gui(&mut self, action: GuiSketchChamferAction) -> Result<bool, String> {
        missing_sketch_owner(&format!("sketch chamfer {action:?}"))
    }
    /// Update or finish the 2D Sketch Fillet tool; example: `work.sketch_fillet_from_gui(action)?`.
    fn sketch_fillet_from_gui(&mut self, action: GuiSketchFilletAction) -> Result<bool, String> {
        missing_sketch_owner(&format!("sketch fillet {action:?}"))
    }
    /// Update or finish the 2D Sketch Polygon tool; example: `work.sketch_polygon_from_gui(action)?`.
    fn sketch_polygon_from_gui(&mut self, action: GuiSketchPolygonAction) -> Result<bool, String> {
        missing_sketch_owner(&format!("sketch polygon {action:?}"))
    }
    fn dismiss_sketch_placement_failure(&mut self) -> Result<bool, String> {
        missing_sketch_owner("dismiss sketch placement failure")
    }
    /// Start or cancel the sketch Trim tool; example: `work.sketch_trim_from_gui(action)?`.
    fn sketch_trim_from_gui(&mut self, action: GuiSketchTrimAction) -> Result<bool, String> {
        missing_sketch_owner(&format!("sketch trim {action:?}"))
    }
    /// Start or cancel the sketch Extend tool; example: `work.sketch_extend_from_gui(action)?`.
    fn sketch_extend_from_gui(&mut self, action: GuiSketchExtendAction) -> Result<bool, String> {
        missing_sketch_owner(&format!("sketch extend {action:?}"))
    }
    /// Start or cancel the sketch Split tool; example: `work.sketch_split_from_gui(action)?`.
    fn sketch_split_from_gui(&mut self, action: GuiSketchSplitAction) -> Result<bool, String> {
        missing_sketch_owner(&format!("sketch split {action:?}"))
    }
    /// Start, toggle, continue, or cancel the sketch Offset tool.
    fn sketch_offset_from_gui(&mut self, action: GuiSketchOffsetAction) -> Result<bool, String> {
        missing_sketch_owner(&format!("sketch offset {action:?}"))
    }
    /// Start, pick, toggle Self Symmetric, apply, or close the sketch Mirror tool.
    fn sketch_mirror_from_gui(&mut self, action: GuiSketchMirrorAction) -> Result<bool, String> {
        missing_sketch_owner(&format!("sketch mirror {action:?}"))
    }
    /// Apply a curve display intent. Example: `work.sketch_curvature_from_gui(action)?`.
    fn sketch_curvature_from_gui(&mut self, action: GuiCurvatureAction) -> Result<bool, String> {
        missing_sketch_owner(&format!("sketch curvature {action:?}"))
    }
    /// Apply a spline editing or placement intent.
    fn sketch_spline_from_gui(&mut self, action: GuiSplineAction) -> Result<bool, String> {
        missing_sketch_owner(&format!("sketch spline {action:?}"))
    }
    /// Open a text hit in a Ready sketch, for example `work.edit_sketch_text_at(pixel, window)?`.
    fn edit_sketch_text_at(
        &mut self,
        _: [i32; 2],
        _: &dyn crate::HeadWindow,
    ) -> Result<bool, String> {
        Ok(false)
    }
    /// Update the text tool draft, for example `work.sketch_text_from_gui(action)?`.
    fn sketch_text_from_gui(&mut self, action: GuiSketchTextAction) -> Result<bool, String> {
        missing_sketch_owner(&format!("sketch text {action:?}"))
    }
    /// Delete checked editor picks through their owner; example: `work.delete_sketch_selection_from_gui()?`.
    fn delete_sketch_selection_from_gui(&mut self) -> Result<bool, String> {
        Err("Delete Sketch Selection: expected a document editor owner".into())
    }
    /// Activate a supported placement engine; example: `work.place_sketch_tool_from_gui(GuiSketchTool::Circle)?`.
    fn place_sketch_tool_from_gui(&mut self, tool: GuiSketchTool) -> Result<bool, String> {
        missing_sketch_owner(&format!("{tool:?}"))
    }
    /// Read authored and preview labels without changing history; example: `work.sketch_dimension_annotations()?` before projection.
    fn sketch_dimension_annotations(&self) -> Result<crate::HeadDimensionAnnotations, String> {
        Ok(Default::default())
    }
    /// Route a dimension intent to its checked owner draft; example: `work.dimension_tool_from_gui(&GuiDimensionAction::Start)?`.
    fn dimension_tool_from_gui(&mut self, action: &GuiDimensionAction) -> Result<bool, String> {
        missing_sketch_owner(&format!("dimension action {action:?}"))
    }
    /// Start a checked geometric constraint tool; example: `work.constrain_sketch_from_gui(GuiSketchConstraint::Horizontal)?;`.
    fn constrain_sketch_from_gui(&mut self, choice: GuiSketchConstraint) -> Result<bool, String> {
        missing_sketch_owner(&format!("constraint {choice:?}"))
    }
    /// Enter or finish the owner sketch edit; example: `work.edit_sketch_from_gui(true)?`.
    fn edit_sketch_from_gui(&mut self, start: bool) -> Result<bool, String> {
        missing_sketch_owner(&format!("GUI sketch start={start}"))
    }
    /// Consume a committed authoring update; example: `work.take_sketch_scene()?` after polling history.
    fn take_sketch_scene(&mut self) -> Result<Option<crate::HeadSketchSceneUpdate>, String> {
        Ok(None)
    }
    /// Set the session's committed sketch overlay switch, as in Object Visibility.
    fn set_sketch_overlays(&mut self, _visible: bool) -> bool {
        false
    }
    /// End an edit whose view could not be prepared; example: `work.decline_sketch_edit(cause)?` after a camera refusal.
    fn decline_sketch_edit(&mut self, cause: String) -> Result<(), String> {
        missing_sketch_owner(&format!("sketch edit framing {cause}")).map(|_| ())
    }
    /// Copy the current placed sketch edit; example: `work.sketch_edit()` before camera synchronization.
    fn sketch_edit(&self) -> Option<crate::HeadSketchEdit> {
        None
    }
    /// Copy the current transient authoring graph; example: `work.sketch_preview()` before drawing.
    fn sketch_preview(&self) -> Option<oblikovati_viewport::ViewportSketchPreview> {
        None
    }
    crate::work_sketch_geometry_format::sketch_geometry_format_work_methods!();
}
fn missing_sketch_owner(action: &str) -> Result<bool, String> {
    Err(format!("{action}: expected an active sketch owner"))
}
