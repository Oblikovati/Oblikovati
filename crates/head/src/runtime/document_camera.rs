// SPDX-License-Identifier: GPL-2.0-only
//! Document open/save shell actions and viewport camera synchronization on [`DesktopRuntime`].

use super::{DesktopRuntime, scene_upload};
use oblikovati_api::wire::{
    ActivateDocumentArgs, CloseDocumentArgs, OpenDocumentArgs, SaveDocumentAsArgs,
};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::GuiShellAction;
use oblikovati_workspace::{DocumentFiles, WorkspaceDisplaySnapshot};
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
    /// assert!(rt.shell().prompt_preferences().save_changes.is_durable());
    /// ```
    pub fn with_prompt_prefs_path(mut self, path: Option<PathBuf>) -> Result<Self, String> {
        if let Some(ref persist_path) = path {
            let loaded = super::prompt_preferences::load_from_path(persist_path)?;
            self.shell.set_prompt_preferences(loaded);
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
        self.frame.browser_rows.clear();
        self.frame.window_title = "Oblikovati".into();
        self.frame.scene_dirty = true;
    }

    fn apply_loaded_display_snapshot(&mut self, snapshot: &WorkspaceDisplaySnapshot) {
        self.current_scene = scene_upload::build_viewport_scene(snapshot);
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
        match action {
            GuiShellAction::OpenDocument(req) => self.open_document_shell_action(req),
            GuiShellAction::Save => self.save_active_document_shell_action(),
            GuiShellAction::SaveDocumentAs(req) => self.save_document_as_shell_action(req),
            GuiShellAction::ActivateDocument(req) => self.activate_document_shell_action(req),
            GuiShellAction::CloseDocument(req) => self.close_document_shell_action(req),
            GuiShellAction::SetPromptFrequency { prompt, frequency } => {
                self.apply_prompt_frequency_action(*prompt, *frequency);
            }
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
        match self
            .workspace
            .save_document(doc_id, &self.version, &mut self.guids)
        {
            Ok(_) => self.status_message = "Saved document".into(),
            Err(err) => self.status_message = err.to_string(),
        }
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

    fn finish_active_sketch_shell_action(&mut self) {
        self.frame.active_sketch_doc = None;
        drop(self.sketch_panels.cancel());
        self.shell.close_sketch_panel();
        self.status_message = "Finished sketch".into();
    }

    fn apply_prompt_frequency_action(
        &mut self,
        prompt: oblikovati_model::application_prompts::ApplicationPrompt,
        frequency: oblikovati_model::application_prompts::PromptFrequency,
    ) {
        let kind = super::prompt_preferences::map_prompt_kind(prompt);
        let mapped = super::prompt_preferences::map_prompt_frequency(frequency);
        self.shell.set_prompt_frequency(kind, mapped);
        let Some(path) = self.frame.prompt_prefs_path.as_deref() else {
            return;
        };
        if let Err(err) = super::prompt_preferences::persist_prompt_update(path, kind, mapped) {
            self.status_message = err;
        }
    }
}

fn resolve_action_document_id(requested: u64, active: Option<DocumentId>) -> Option<DocumentId> {
    if requested == 0 {
        return active;
    }
    DocumentId::new(requested).ok()
}
