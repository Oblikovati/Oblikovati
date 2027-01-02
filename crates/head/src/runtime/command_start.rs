// SPDX-License-Identifier: GPL-2.0-only
//! Start a command or the edit of a feature, and open or close its panel.

mod last_command;

pub(super) use last_command::LastCommand;

use super::{DesktopRuntime, shell_actions};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::{DatumFeatureId, FeatureId};
use oblikovati_gui::GuiSourceBreadcrumb;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Unified Model Browser Edit entry point (shared by right-click `"Edit Feature"` and double-click).
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.open_feature_edit(oblikovati_foundation::FeatureId::new(1).unwrap());
    /// ```
    pub fn open_feature_edit(&mut self, feature_id: FeatureId) -> Result<(), String> {
        if self.edit_drawing_view_by_feature_id(feature_id)? {
            return Ok(());
        }
        let doc_id = self
            .workspace
            .active_document_id()
            .ok_or_else(|| "edit feature: no active document".to_owned())?;
        let spec = self
            .workspace
            .edit_feature_in_repl(doc_id, feature_id)
            .map_err(|e| e.to_string())?;
        // A form opens in the Freeform environment, as it does when the user makes it.
        self.note_contextual_environment(&spec.command_id);
        self.activate_repl_panel(spec);
        self.start_with_presets();
        self.name_edited_source(DatumFeatureId(feature_id.raw()));
        Ok(())
    }

    fn name_edited_source(&mut self, feature: DatumFeatureId) {
        let browser = self.frame.projection.browser();
        let source = browser.and_then(|it| GuiSourceBreadcrumb::of_feature(it, feature));
        self.shell.property_panel_mut().name_source(source);
    }

    pub(super) fn dismiss_all_domain_panels(&mut self, escape_repl: bool) {
        if self.drawing_canvas.active_panel().is_some() {
            drop(self.drawing_canvas.cancel());
        }
        self.assembly_viewport.cancel();
        self.frame.pattern = None;
        self.frame.copies = None;
        let _ = self.close_simplify();
        self.end_free_move();
        self.report_closed_placement();
        self.part_panel.cancel();
        self.sketch3d_panels.cancel();
        self.frame.end_canvas_tools();
        self.frame.model_measure = None;
        self.end_surface_tools();
        if escape_repl {
            drop(self.workspace.escape_command_line());
        }
    }

    fn end_surface_tools(&mut self) {
        self.end_locator_tools();
        self.frame.end_pointer_tools();
        self.end_dynamic_section();
        self.end_section_editor();
        self.end_plane_editor();
    }

    pub(super) fn activate_repl_panel(&mut self, spec: oblikovati_command_core::PropertyPanelSpec) {
        self.dismiss_all_domain_panels(false);
        // A menu that was open would come back when the tool ends (centerline-11).
        self.frame.viewport_menu.close();
        self.status_message = self.active_tool_prompt_or(&spec.title);
        self.open_tool_panel(spec);
    }

    /// Start any catalog command by ID or alias, opening [`oblikovati_gui::GenericPropertyPanel`] when interactive.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.start_command("Part.Extrude");
    /// ```
    pub fn start_command(&mut self, command_id: &str) -> Result<(), String> {
        let raw_id = command_id;
        let command_id = shell_actions::command_names::panel_name(command_id);
        self.refuse_deferred_command(command_id)?;
        if self.try_dispatch_known_command(command_id)? {
            self.note_started_command(raw_id);
            return Ok(());
        }
        if !self.workspace.repl().has_tool(command_id) {
            shell_actions::command_names::require_available(command_id)?;
        }
        // An open tool takes a word that is not a command as its input.
        let word = command_id.split_whitespace().next().unwrap_or_default();
        if self.workspace.catalog().resolve_id_or_alias(word).is_none() {
            return Err(format!("unknown command {word:?}"));
        }
        self.execute_command_line_fallback(command_id)
    }

    fn note_started_command(&mut self, command_id: &str) {
        self.note_last_command(command_id);
        self.note_contextual_environment(command_id);
        self.follow_view_projection("");
        self.press_vector_button("");
    }

    fn note_contextual_environment(&mut self, command_id: &str) {
        self.frame.continuous_picks.note_command(command_id);
        if command_id.starts_with("Freeform.") && command_id != "Freeform.Finish" {
            self.frame.in_freeform = true;
        } else if matches!(command_id, "Part.ShapeGenerator" | "Manage.ShapeGenerator")
            || command_id.starts_with("Analysis.")
        {
            self.frame.in_shape_generator = true;
        }
    }

    fn try_dispatch_known_command(&mut self, command_id: &str) -> Result<bool, String> {
        Ok(self.runs_frame_command(command_id)?
            || self.try_start_primitive(command_id)?
            || self.workspace.start_addin_command(command_id)?
            || self.try_builtin_workspace_command(command_id)?
            || self.try_spatial_sketch_command(command_id)?
            || self.try_open_panel_choice(command_id)?
            || self.try_open_declarative_panel(command_id)?
            || self.try_start_repl_tool(command_id)
            || self.try_catalog_action(command_id)?)
    }

    pub(super) fn try_start_repl_tool(&mut self, command_id: &str) -> bool {
        let Ok(spec) = self
            .workspace
            .start_command_in_repl(command_id, ToolLaunchMode::Create)
        else {
            return false;
        };
        self.restart_table_panel();
        self.end_path_text();
        self.frame.blocks.placing = false;
        // The loops and the report of an earlier start can be of a different document (#4430).
        self.frame.sketch_input.regions = Default::default();
        let spec = self.active_tool_panel_spec().unwrap_or(spec);
        self.activate_repl_panel(spec);
        self.start_with_presets();
        self.prepare_sketch_tool(command_id);
        self.use_objects_in_panel(command_id);
        true
    }

    pub(super) fn execute_command_line_fallback(&mut self, command_id: &str) -> Result<(), String> {
        let res = self.workspace.submit_command_line(command_id);
        if !res.error.is_empty() {
            return Err(res.error);
        }
        self.dismiss_all_domain_panels(false);
        if let Some(spec) = self.active_tool_panel_spec() {
            self.open_tool_panel(spec);
        } else {
            self.shell.close_property_panel();
        }
        self.sync_display_from_workspace()?;
        self.status_message = if res.prompt.is_empty() {
            format!("Executed {command_id}")
        } else {
            res.prompt
        };
        Ok(())
    }

    /// What the status bar shows when nothing new happened: the prompt of the command, or Ready.
    pub(super) fn resting_status(&self) -> String {
        let next = self.sketch_move_stage_prompt();
        let next = next.or_else(|| self.feature_pick_prompt());
        self.active_tool_prompt_or(next.unwrap_or("Ready"))
    }

    pub(super) fn active_tool_prompt_or(&self, fallback: &str) -> String {
        self.workspace
            .repl()
            .active_tool()
            .map(|t| t.prompt().to_owned())
            .unwrap_or_else(|| fallback.to_owned())
    }
}
