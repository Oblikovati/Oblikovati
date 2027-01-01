// SPDX-License-Identifier: GPL-2.0-only
//! Document open/save shell actions and viewport camera synchronization on [`DesktopRuntime`].

use super::{DesktopRuntime, scene_upload, view_tools::optics::drawn_camera};
use oblikovati_api::wire::{
    ActivateDocumentArgs, CloseDocumentArgs, OpenDocumentArgs, SaveDocumentAsArgs,
};
use oblikovati_foundation::{ApplicationPrompt, DocumentId};
use oblikovati_gui::GuiShellAction;
use oblikovati_workspace::{DocumentFiles, OpenDocument, WorkspaceDisplaySnapshot};
use std::path::{Path, PathBuf};

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Configure an optional filesystem path (`options.yaml`) for loading and persisting prompt
    /// preferences. Returns an error if an existing file cannot be read or parsed.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_head::runtime::DesktopRuntime;
    /// use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0")
    ///     .unwrap()
    ///     .with_prompt_prefs_path(None)
    ///     .unwrap();
    /// assert!(rt.close_prompt().is_none());
    /// ```
    pub fn with_prompt_prefs_path(mut self, path: Option<PathBuf>) -> Result<Self, String> {
        if let Some(ref persist_path) = path {
            let loaded = super::prompt_preferences::load_from_path(persist_path)?;
            self.frame.prompt_preferences = loaded;
            self.frame.recent = super::recent_documents::RecentFiles::load(persist_path)?;
            self.frame.panel_presets = super::panel_presets::load(persist_path)?;
            self.load_tool_options(persist_path)?;
            self.load_display_scales(persist_path)?;
            self.load_part_grid(persist_path)?;
            self.load_themes(persist_path)?;
            self.load_application_options(persist_path);
            self.load_ribbon_settings(persist_path);
            self.load_saved_project_and_template(persist_path)?;
        }
        self.frame.prompt_prefs_path = path;
        Ok(self)
    }

    fn load_tool_options(&mut self, persist_path: &Path) -> Result<(), String> {
        use super::shell_actions::{clean_up, file_tools::checkpoints, studio_tools};
        self.frame.clean_up = clean_up::load(persist_path)?;
        self.frame.checkpoints = checkpoints::load(persist_path)?;
        self.frame.shader_folders = studio_tools::load_shader_folders(persist_path)?;
        Ok(())
    }

    fn load_saved_project_and_template(&mut self, persist_path: &Path) -> Result<(), String> {
        let saved_project: Option<PathBuf> =
            super::prompt_preferences::load_section(persist_path, "active_project_file")?;
        if let Some(project_file) = saved_project.filter(|p| p.is_file()) {
            let _ = self.workspace.load_project_file(&project_file);
        }
        let saved_template: Option<PathBuf> =
            super::prompt_preferences::load_section(persist_path, "last_project_template")?;
        self.frame.templates.last_saved_template = saved_template.clone();
        self.shell.remember_project_template(saved_template);
        Ok(())
    }

    pub(super) fn apply_display_snapshot(&mut self, snapshot: Option<WorkspaceDisplaySnapshot>) {
        match snapshot {
            Some(mut snapshot) => {
                self.leave_only_sketch(&mut snapshot);
                self.apply_loaded_display_snapshot(&snapshot);
            }
            None => self.reset_empty_display_scene(),
        }
    }

    fn reset_empty_display_scene(&mut self) {
        self.current_scene = scene_upload::empty_viewport_scene();
        self.frame.scene_bounds = None;
        self.frame.sketches.show(None);
        self.frame.annotations.clear();
        self.frame.browser_rows.clear();
        self.frame.center_of_gravity = None;
        self.frame.cog_visible = false;
        self.frame.window_title = "Oblikovati".into();
        self.frame.scene_dirty = true;
    }

    fn apply_loaded_display_snapshot(&mut self, snapshot: &WorkspaceDisplaySnapshot) {
        self.show_scene(snapshot);
        self.frame.sketches.show(snapshot.sketches.clone());
        self.refresh_sketch_annotations();
        self.refresh_measure_report();
        self.frame.browser_rows = scene_upload::build_browser_rows(&snapshot.browser_features);
        self.sync_analysis_browser_row();
        self.frame.window_title = format!("{} - Oblikovati", snapshot.title);
        self.name_front_window();
    }

    /// A new name, or a change that no face shows, gives the same triangles. They stay in the view,
    /// because a mesh can have a million of them (#4405).
    fn show_scene(&mut self, snapshot: &WorkspaceDisplaySnapshot) {
        let scene = self.dressed_scene(snapshot);
        if scene == self.current_scene {
            return;
        }
        self.frame.scene_bounds = super::origin_items::scene_bounds(&scene);
        self.current_scene = scene;
        self.frame.scene_dirty = true;
    }

    pub(super) fn sync_camera_from_workspace(&mut self) {
        let next_cam = drawn_camera(self.workspace.camera());
        if next_cam != self.current_camera {
            self.current_camera = next_cam;
            self.frame.camera_dirty = true;
        }
    }

    pub(super) fn try_document_shell_action(&mut self, action: &GuiShellAction) -> bool {
        if self.try_prompt_modal_shell_action(action) {
            return true;
        }
        match action {
            GuiShellAction::OpenDocument(req) => self.open_document_shell_action(req),
            GuiShellAction::Save => self.save_active_document_shell_action(),
            GuiShellAction::SaveDocumentAs(req) => self.save_document_as_shell_action(req),
            GuiShellAction::ActivateDocument(req) => self.activate_document_shell_action(req),
            GuiShellAction::CloseDocument(req) => self.close_document_shell_action(req),
            GuiShellAction::FinishSketch => self.finish_active_sketch_shell_action(),
            GuiShellAction::Exit => self.handle_close_requested(),
            _ => return false,
        }
        true
    }

    fn save_active_document_shell_action(&mut self) {
        let Some(doc_id) = self.workspace.active_document_id() else {
            self.status_message = "Save: no active document".into();
            return;
        };
        if let Err(err) = self.save_or_prompt_save_as(doc_id) {
            self.status_message = err;
        }
    }

    pub(super) fn save_or_prompt_save_as(&mut self, doc_id: DocumentId) -> Result<(), String> {
        if self.guard_sketch_before_save(doc_id) {
            return Ok(());
        }
        if !self.document_has_path(doc_id) {
            if !self.save_simplified(doc_id)? {
                self.shell.request_save_path(doc_id.raw())?;
                self.status_message = "Save As required for unsaved document".into();
            }
            return Ok(());
        }
        let _ = self
            .workspace
            .save_document(doc_id, &self.version, &mut self.guids)
            .map_err(|err| err.to_string())?;
        self.status_message = "Saved document".into();
        Ok(())
    }

    fn document_has_path(&self, doc_id: DocumentId) -> bool {
        self.workspace
            .documents()
            .get(&doc_id)
            .and_then(OpenDocument::path)
            .is_some()
    }

    pub(super) fn guard_sketch_before_save(&mut self, doc_id: DocumentId) -> bool {
        if !self.is_sketch_authoring_active(Some(doc_id)) {
            return false;
        }
        if self.is_prompt_suppressed(ApplicationPrompt::ExitEnvironment) {
            self.finish_active_sketch_shell_action();
            return false;
        }
        self.shell.request_save_exit_environment(doc_id.raw());
        true
    }

    /// A document with several windows shows the one that was in front before.
    fn activate_document_shell_action(&mut self, req: &ActivateDocumentArgs) {
        let windows = self.workspace.document_windows();
        let mut own = windows.iter().filter(|it| it.document.raw() == req.id);
        let front = own.find(|window| window.active);
        let id = front.map_or(req.id, |window| window.id());
        if let Err(cause) = self.activate_document_window(id) {
            self.status_message = cause;
        }
    }

    /// The window keeps nothing of a document that is no longer open.
    pub(super) fn forget_closed_document(&mut self) {
        self.forget_closed_sketch();
        self.forget_windows_of_closed_documents();
        self.forget_closed_deferred_drawings();
    }

    fn close_document_shell_action(&mut self, req: &CloseDocumentArgs) {
        let Ok(doc_id) = DocumentId::new(req.id) else {
            return;
        };
        if let Err(err) = self.workspace.close_document(doc_id, req.force) {
            self.status_message = err.to_string();
            return;
        }
        self.forget_closed_document();
        self.status_message = "Ready".into();
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
    }

    pub(super) fn open_document_shell_action(&mut self, req: &OpenDocumentArgs) {
        if self.give_link_source_file(&req.full_document_name) {
            return;
        }
        if self.frame.drawing_prompt.chooses_model {
            if self.give_layout_file(&req.full_document_name) {
                return;
            }
            if let Err(cause) = self.give_model_file(&req.full_document_name) {
                self.status_message = cause;
            }
            return;
        }
        if let Err(err) =
            self.open_workspace_document(Path::new(&req.full_document_name), req.express)
        {
            self.status_message = err;
        }
    }

    pub(super) fn open_workspace_document(
        &mut self,
        path: &Path,
        express: bool,
    ) -> Result<(), String> {
        self.workspace
            .open_document_with_options(path, express, &self.version, &mut self.guids)
            .map_err(|err| format!("Open {path:?}: {err}"))?;
        self.status_message = "Ready".into();
        self.sync_display_from_workspace().map(drop)
    }

    fn save_document_as_shell_action(&mut self, req: &SaveDocumentAsArgs) {
        let Some(doc_id) =
            resolve_action_document_id(req.document, self.workspace.active_document_id())
        else {
            self.status_message = "Save As: no active document".into();
            return;
        };
        let dest = Path::new(&req.new_full_document_name);
        match self
            .workspace
            .save_document_as(doc_id, dest, &self.version, &mut self.guids)
        {
            Ok(_) => self.status_message = "Saved document".into(),
            Err(err) => self.status_message = err.to_string(),
        }
    }

    pub(super) fn finish_active_sketch_shell_action(&mut self) {
        if self.finish_block_and_keep_sketch() {
            return;
        }
        let finished_sketch = self.active_sketch();
        let finished = self.frame.edited_sketch;
        self.keep_waiting_part_panel();
        let left = self.leave_edited_sketch();
        self.stop_sketch_tools();
        if let Err(err) = left {
            self.frame.pending_part_panel = None;
            self.status_message = err;
            return;
        }
        self.note_finished_sketch(finished);
        self.reopen_pending_part_panel(finished_sketch);
    }

    /// A feature command that waits for the profile of the open sketch continues after it.
    fn keep_waiting_part_panel(&mut self) {
        let waiting = self.active_part_panel();
        self.frame.pending_part_panel = self.frame.pending_part_panel.take().or(waiting);
    }

    fn stop_sketch_tools(&mut self) {
        self.frame.sketch_move = None;
        self.clear_sketch_operation_prompts();
        drop(self.workspace.escape_command_line());
        self.shell.close_property_panel();
    }

    fn reopen_pending_part_panel(
        &mut self,
        sketch: Option<oblikovati_foundation::DocumentSketchId>,
    ) {
        // The sketch is closed and no command runs, as at the start (construction-05).
        self.status_message = "Ready".into();
        let Some(kind) = self.frame.pending_part_panel.take() else {
            return;
        };
        self.open_part_panel(kind, oblikovati_command_core::ToolLaunchMode::Create);
        if let Some(sketch) = sketch {
            let _ = self.offer_row_to_panel(&format!("sketch:{}", sketch.0));
        }
    }
}

fn resolve_action_document_id(requested: u64, active: Option<DocumentId>) -> Option<DocumentId> {
    if requested == 0 {
        return active;
    }
    DocumentId::new(requested).ok()
}
