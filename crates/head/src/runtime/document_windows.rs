// SPDX-License-Identifier: GPL-2.0-only
//! More than one window on a document: each has its own camera and its own sketch edit (#4308).

use super::DesktopRuntime;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiCommandState, GuiDocumentWindow};
use oblikovati_workspace::{DocumentFiles, DocumentWindow, Workspace};

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_document_window(&mut self) -> Result<(), String> {
        self.change_window(|workspace| {
            let opened = workspace.open_document_window();
            opened.map(|_| ()).map_err(|cause| cause.to_string())
        })
    }

    /// A document with one window has its own identity as the identity of the window.
    pub(super) fn activate_document_window(&mut self, id: u64) -> Result<(), String> {
        let several = self.workspace.document_windows();
        let numbered = several.iter().any(|window| window.id() == id);
        self.change_window(|workspace| {
            if numbered {
                return workspace
                    .activate_document_window(id)
                    .map_err(|cause| cause.to_string());
            }
            let document = DocumentId::new(id).map_err(|cause| cause.to_string())?;
            let shown = workspace.set_active_document(document);
            shown.map_err(|cause| cause.to_string())
        })
    }

    /// The document and its unsaved work stay open in the other window.
    pub(super) fn close_document_window(&mut self, id: u64) -> Result<(), String> {
        self.change_window(|workspace| {
            let closed = workspace.close_document_window(id);
            closed.map_err(|cause| cause.to_string())
        })?;
        self.frame.parked_sketches.remove(&id);
        Ok(())
    }

    pub(super) fn change_window(
        &mut self,
        change: impl FnOnce(&mut Workspace<F>) -> Result<(), String>,
    ) -> Result<(), String> {
        self.follow_front_window()?;
        let changed = change(&mut self.workspace);
        self.follow_front_window()?;
        self.sync_section_view_for_active_document();
        self.sync_display_from_workspace()?;
        self.name_front_window();
        changed
    }

    /// The sketch edit of the window that goes to the back waits there for its return.
    ///
    /// A click and an API call can both change the window, so this compares and does not ask who did.
    pub(super) fn follow_front_window(&mut self) -> Result<(), String> {
        let front = self.front_window_id();
        let left = std::mem::replace(&mut self.frame.front_window, front);
        if left == front {
            return Ok(());
        }
        let edited = self.frame.edited_sketch;
        if let Some((window, sketch)) = left.zip(edited) {
            self.frame.parked_sketches.insert(window, sketch);
        }
        let waiting = front.and_then(|window| self.frame.parked_sketches.remove(&window));
        match waiting {
            Some(sketch) => self.resume_sketch_edit(sketch),
            None => self.leave_edited_sketch(),
        }
    }

    pub(super) fn front_window_id(&self) -> Option<u64> {
        let document = self.workspace.active_document_id()?;
        let front = self.front_of_several(document);
        Some(front.map_or(document.raw(), |window| window.id()))
    }

    fn front_of_several(&self, document: DocumentId) -> Option<DocumentWindow> {
        let mut windows = self.workspace.document_windows().into_iter();
        windows.find(|window| window.document == document && window.active)
    }

    /// The title has the number of the window only while the document has several.
    pub(super) fn name_front_window(&mut self) {
        let Some(document) = self.workspace.active_document() else {
            return;
        };
        let (id, name) = (document.id(), document.display_name().to_owned());
        let windows = self.workspace.document_windows();
        let several = windows
            .iter()
            .filter(|window| window.document == id)
            .count()
            > 1;
        let front = self.front_of_several(id).filter(|_| several);
        let number = front.map(|window| format!(":{}", window.number));
        let number = number.unwrap_or_default();
        self.frame.window_title = format!("{name}{number} - Oblikovati");
    }

    pub(super) fn apply_document_windows(&self, commands: &mut GuiCommandState) {
        let windows = self.workspace.document_windows();
        commands.document_windows = windows
            .iter()
            .map(|window| GuiDocumentWindow {
                id: window.id(),
                document: window.document.raw(),
                number: window.number,
            })
            .collect();
        commands.window_views = self.workspace.named_windows().into_iter().collect();
        commands.active_window = self.front_window_id();
        if let Some(browser) = &mut commands.browser {
            browser.cameras = self.workspace.camera_names();
        }
    }

    /// A closed document takes its windows and their sketch edits with it.
    pub(super) fn forget_windows_of_closed_documents(&mut self) {
        let documents = self.workspace.documents();
        self.frame
            .parked_sketches
            .retain(|_, sketch| documents.contains_key(&sketch.document));
    }
}
