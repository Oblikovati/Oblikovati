// SPDX-License-Identifier: GPL-2.0-only
//! Shell built-in commands handled by [`DesktopRuntime`] before the workspace command catalog:
//! Software Update, Home view, Cancel, and active-document Undo, Redo, and Save (#4304).

use super::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_software_update_modal(&mut self) {
        let dirty = self.has_unsaved_documents();
        self.shell.set_update_snapshot(self.updater.snapshot(dirty));
        self.shell.software_update_mut().set_open(true);
        self.status_message = "Software Update".into();
    }

    pub(super) fn reset_camera_to_home(&mut self) {
        *self.workspace.camera_mut() = oblikovati_workspace::CameraState::default();
        self.sync_camera_from_workspace();
        self.status_message = "Home view".into();
    }

    pub(super) fn try_builtin_workspace_command(
        &mut self,
        command_id: &str,
    ) -> Result<bool, String> {
        match command_id {
            "Help.CheckForUpdates" => {
                self.open_software_update_modal();
                return Ok(true);
            }
            "View.Home" | "view.home" | "View.Orient.Iso" | "View.FitAll" | "view.fit_all" => {
                self.reset_camera_to_home();
                return Ok(true);
            }
            "Cancel" | "Command.Cancel" => {
                self.escape_active_interaction();
                return Ok(true);
            }
            _ => {}
        }
        self.try_active_document_builtin_command(command_id)
    }

    fn try_active_document_builtin_command(&mut self, command_id: &str) -> Result<bool, String> {
        let Some(active) = self.workspace.active_document_id() else {
            return Ok(false);
        };
        self.dispatch_active_doc_builtin(active, command_id)
    }

    fn dispatch_active_doc_builtin(
        &mut self,
        active: oblikovati_foundation::DocumentId,
        command_id: &str,
    ) -> Result<bool, String> {
        match command_id {
            "Edit.Undo" => self.builtin_undo(active),
            "Edit.Redo" => self.builtin_redo(active),
            "File.Save" => self.builtin_save(active),
            _ => Ok(false),
        }
    }

    fn builtin_undo(&mut self, active: oblikovati_foundation::DocumentId) -> Result<bool, String> {
        self.workspace.undo(active).map_err(|e| e.to_string())?;
        self.frame
            .applied_sketch_constraints
            .retain(|(id, ..)| *id != active);
        let _ = self.sync_display_from_workspace()?;
        self.status_message = "Undid last edit".into();
        Ok(true)
    }

    fn builtin_redo(&mut self, active: oblikovati_foundation::DocumentId) -> Result<bool, String> {
        self.workspace.redo(active).map_err(|e| e.to_string())?;
        let _ = self.sync_display_from_workspace()?;
        self.status_message = "Redid edit".into();
        Ok(true)
    }

    fn builtin_save(&mut self, active: oblikovati_foundation::DocumentId) -> Result<bool, String> {
        if self.guard_sketch_before_save(active) {
            return Ok(true);
        }
        self.workspace
            .save_document(active, &self.version, &mut self.guids)
            .map_err(|e| e.to_string())?;
        self.status_message = "Saved document".into();
        Ok(true)
    }
}
