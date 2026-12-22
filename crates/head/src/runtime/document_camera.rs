// SPDX-License-Identifier: GPL-2.0-only
//! Document open/save shell actions and viewport camera synchronization on [`DesktopRuntime`].

use super::{DesktopRuntime, scene_upload};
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
        }
        self.frame.prompt_prefs_path = path;
        Ok(self)
    }

    pub(super) fn apply_display_snapshot(&mut self, snapshot: Option<WorkspaceDisplaySnapshot>) {
        match snapshot {
            Some(snapshot) => self.apply_loaded_display_snapshot(&snapshot),
            None => self.reset_empty_display_scene(),
        }
    }

    fn reset_empty_display_scene(&mut self) {
        self.current_scene = scene_upload::empty_viewport_scene();
        self.frame.sketches.show(None);
        self.frame.browser_rows.clear();
        self.frame.window_title = "Oblikovati".into();
        self.frame.scene_dirty = true;
    }

    fn apply_loaded_display_snapshot(&mut self, snapshot: &WorkspaceDisplaySnapshot) {
        let base_scene = scene_upload::build_viewport_scene(snapshot);
        let sectioned = self.clip_scene_for_active_section(base_scene);
        self.current_scene = self.clip_scene_for_live_planes(sectioned);
        self.frame.sketches.show(snapshot.sketches.clone());
        self.frame.browser_rows = scene_upload::build_browser_rows(&snapshot.browser_features);
        self.frame.window_title = format!("{} - Oblikovati", snapshot.title);
        self.frame.scene_dirty = true;
    }

    pub(super) fn sync_camera_from_workspace(&mut self) {
        let next_cam = scene_upload::build_viewport_camera(self.workspace.camera());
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
            GuiShellAction::EditSketch { document, .. } => self.edit_sketch_shell_action(*document),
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
        let has_path = self
            .workspace
            .documents()
            .get(&doc_id)
            .and_then(OpenDocument::path)
            .is_some();
        if !has_path {
            self.shell.request_save_path(doc_id.raw())?;
            self.status_message = "Save As required for unsaved document".into();
            return Ok(());
        }
        let _ = self
            .workspace
            .save_document(doc_id, &self.version, &mut self.guids)
            .map_err(|err| err.to_string())?;
        self.status_message = "Saved document".into();
        Ok(())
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

    fn activate_document_shell_action(&mut self, req: &ActivateDocumentArgs) {
        let Ok(doc_id) = DocumentId::new(req.id) else {
            return;
        };
        if let Err(err) = self.workspace.set_active_document(doc_id) {
            self.status_message = err.to_string();
            return;
        }
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
    }

    fn close_document_shell_action(&mut self, req: &CloseDocumentArgs) {
        let Ok(doc_id) = DocumentId::new(req.id) else {
            return;
        };
        if let Err(err) = self.workspace.close_document(doc_id, req.force) {
            self.status_message = err.to_string();
            return;
        }
        self.frame
            .applied_sketch_constraints
            .retain(|(id, ..)| *id != doc_id);
        if self.frame.active_sketch_doc == Some(doc_id) {
            self.frame.active_sketch_doc = None;
        }
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
    }

    fn open_document_shell_action(&mut self, req: &OpenDocumentArgs) {
        let path = Path::new(&req.full_document_name);
        let opened = self.workspace.open_document_with_options(
            path,
            req.express,
            &self.version,
            &mut self.guids,
        );
        if let Err(err) = opened {
            self.status_message = err.to_string();
            return;
        }
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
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

    fn edit_sketch_shell_action(&mut self, document: u64) {
        let Ok(doc_id) = DocumentId::new(document) else {
            return;
        };
        if !self.workspace.documents().contains_key(&doc_id) {
            return;
        }
        self.clear_sketch_operation_prompts();
        self.frame.active_sketch_doc = Some(doc_id);
        self.status_message = "Editing sketch".into();
    }

    fn finish_active_sketch_shell_action(&mut self) {
        self.frame.active_sketch_doc = None;
        self.frame.sketch_move = None;
        self.clear_sketch_operation_prompts();
        drop(self.sketch_panels.cancel());
        self.shell.close_sketch_panel();
        self.status_message = "Finished sketch".into();
    }
}

fn resolve_action_document_id(requested: u64, active: Option<DocumentId>) -> Option<DocumentId> {
    if requested == 0 {
        return active;
    }
    DocumentId::new(requested).ok()
}
