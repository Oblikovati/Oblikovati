// SPDX-License-Identifier: GPL-2.0-only
//! Document open/save shell actions and viewport camera synchronization on [`DesktopRuntime`].

use super::{DesktopRuntime, scene_upload};
use oblikovati_api::wire::{OpenDocumentArgs, SaveDocumentAsArgs};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::GuiShellAction;
use oblikovati_workspace::DocumentFiles;
use std::path::Path;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn sync_camera_from_workspace(&mut self) {
        let next_cam = scene_upload::build_viewport_camera(self.workspace.camera());
        if next_cam != self.current_camera {
            self.current_camera = next_cam;
            self.camera_dirty = true;
        }
    }

    pub(super) fn try_document_shell_action(&mut self, action: &GuiShellAction) -> bool {
        match action {
            GuiShellAction::OpenDocument(req) => {
                self.open_document_shell_action(req);
                true
            }
            GuiShellAction::SaveDocumentAs(req) => {
                self.save_document_as_shell_action(req);
                true
            }
            _ => false,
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
}

fn resolve_action_document_id(requested: u64, active: Option<DocumentId>) -> Option<DocumentId> {
    if requested == 0 {
        return active;
    }
    DocumentId::new(requested).ok()
}
