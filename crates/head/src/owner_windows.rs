// SPDX-License-Identifier: GPL-2.0-only
//! More than one window on a document: each has its own view and its own sketch edit.
use oblikovati_gui::GuiDocumentWindow;

use crate::FIRST_EXTRA_WINDOW;

impl_desktop_owner! {
    /// The window in front; a document with one window is its own window.
    pub(super) fn active_view_slot(&self) -> u64 {
        let Some(document) = self.files.workspace().active_document() else {
            return 0;
        };
        self.selected_window(document)
    }
    pub(super) fn camera_slots(&self) -> std::collections::BTreeMap<u64, u64> {
        self.document_windows
            .iter()
            .map(|window| (window.document, self.selected_window(window.document)))
            .collect()
    }
    fn selected_window(&self, document: u64) -> u64 {
        self.selected_document_windows
            .get(&document)
            .copied()
            .unwrap_or_else(|| self.first_window_of(document))
    }
    fn window_of(&self, id: u64) -> Option<GuiDocumentWindow> {
        self.document_windows
            .iter()
            .copied()
            .find(|window| window.id == id)
    }
    fn first_window_of(&self, document: u64) -> u64 {
        self.document_windows
            .iter()
            .find(|window| window.document == document)
            .map_or(document, |window| window.id)
    }
    /// Open another window on the active document and bring it to the front.
    pub(super) fn new_document_window(&mut self) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or("New window: expected an active document")?;
        if !self
            .document_windows
            .iter()
            .any(|window| window.document == document)
        {
            self.document_windows.push(GuiDocumentWindow {
                id: document,
                document,
                number: 1,
            });
        }
        self.park_active_sketch_edit()?;
        let id = self.next_window_id();
        let number = self.next_window_number(document);
        self.document_windows.push(GuiDocumentWindow {
            id,
            document,
            number,
        });
        self.selected_document_windows.insert(document, id);
        Ok(true)
    }
    fn next_window_id(&mut self) -> u64 {
        self.window_serial += 1;
        FIRST_EXTRA_WINDOW + self.window_serial
    }
    fn next_window_number(&self, document: u64) -> u32 {
        self.document_windows
            .iter()
            .filter(|window| window.document == document)
            .map(|window| window.number)
            .max()
            .map_or(1, |highest| highest + 1)
    }
    /// Bring one window forward: the edit in the window left behind waits for its return.
    pub(super) fn activate_document_window(&mut self, id: u64) -> Result<bool, String> {
        let window = self
            .window_of(id)
            .ok_or_else(|| format!("window {id}: expected an open document window"))?;
        if self.active_view_slot() == id {
            return Ok(false);
        }
        self.require_gui_document_switch(window.document)?;
        self.park_active_sketch_edit()?;
        if self.files.workspace().active_document() != Some(window.document) {
            oblikovati_api::client::Client::new(self.document_host())
                .documents()
                .activate(&oblikovati_api::wire::ActivateDocumentArgs {
                    id: window.document,
                })
                .map_err(|cause| format!("Activate window {id}: {cause}"))?;
        }
        self.selected_document_windows.insert(window.document, id);
        self.resume_parked_sketch_edit(id, window.document)?;
        Ok(true)
    }
    /// Close one of several windows: the document and its unsaved work stay open.
    pub(super) fn close_document_window(&mut self, id: u64) -> Result<bool, String> {
        let window = self
            .window_of(id)
            .ok_or_else(|| format!("window {id}: expected an open document window"))?;
        let count = self
            .document_windows
            .iter()
            .filter(|known| known.document == window.document)
            .count();
        if count < 2 {
            return Err(format!(
                "window {id} of document {}: expected another window on the document",
                window.document
            ));
        }
        let was_selected = self.selected_window(window.document) == id;
        if was_selected && self.files.workspace().active_document() == Some(window.document) {
            // Its edit has no window left; it was a view, so nothing in the recipe changes.
            self.park_active_sketch_edit()?;
        }
        self.parked_sketch_edits.remove(&id);
        self.document_windows.retain(|known| known.id != id);
        self.settle_after_window_close(window.document, was_selected)
    }
    /// The next window comes forward; a lone window leaves the numbered list again.
    fn settle_after_window_close(
        &mut self,
        document: u64,
        was_selected: bool,
    ) -> Result<bool, String> {
        let remaining: Vec<u64> = self
            .document_windows
            .iter()
            .filter(|known| known.document == document)
            .map(|known| known.id)
            .collect();
        let next = remaining[0];
        let implicit = remaining.len() == 1 && next == document;
        if implicit {
            self.document_windows
                .retain(|known| known.document != document);
        }
        if implicit {
            self.selected_document_windows.remove(&document);
        } else if was_selected {
            self.selected_document_windows.insert(document, next);
        }
        if was_selected && self.files.workspace().active_document() == Some(document) {
            self.resume_parked_sketch_edit(next, document)?;
        }
        Ok(true)
    }
    /// A closed document takes all its windows with it.
    pub(super) fn forget_document_windows(&mut self, document: u64) {
        let ids: Vec<u64> = self
            .document_windows
            .iter()
            .filter(|window| window.document == document)
            .map(|window| window.id)
            .collect();
        for id in ids {
            self.parked_sketch_edits.remove(&id);
        }
        self.document_windows
            .retain(|window| window.document != document);
        self.parked_sketch_edits.remove(&document);
        self.selected_document_windows.remove(&document);
        self.initialized_camera_documents.remove(&document);
    }

    pub(super) fn take_initial_document_camera_for_active(
        &mut self,
    ) -> Result<Option<(u64, oblikovati_persistence::package::SavedDocumentCamera)>, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(None);
        };
        if !self.initialized_camera_documents.insert(document) {
            return Ok(None);
        }
        if !self.document_uses_3d_camera(document) {
            return Ok(None);
        }
        let Some(camera) = self.persisted_camera_for_document(document)? else {
            return Ok(None);
        };
        Ok(Some((self.selected_window(document), camera)))
    }

    pub(super) fn initialized_document_camera_slots(&self) -> Vec<(u64, u64)> {
        self.files
            .workspace()
            .documents()
            .iter()
            .copied()
            .filter(|id| {
                self.initialized_camera_documents.contains(id) && self.document_uses_3d_camera(*id)
            })
            .map(|id| (id, self.selected_window(id)))
            .collect()
    }

    pub(super) fn stage_document_cameras(
        &mut self,
        cameras: &[(u64, oblikovati_persistence::package::SavedDocumentCamera)],
    ) {
        for (document, camera) in cameras {
            if self.initialized_camera_documents.contains(document)
                && self.document_uses_3d_camera(*document)
            {
                self.files.keep_saved_camera(*document, camera.clone());
            }
        }
    }

    fn document_uses_3d_camera(&self, document: u64) -> bool {
        self.files
            .workspace()
            .session(document)
            .is_ok_and(|session| session.snapshot().drawing.is_none())
    }

    fn persisted_camera_for_document(
        &self,
        document: u64,
    ) -> Result<Option<oblikovati_persistence::package::SavedDocumentCamera>, String> {
        if let Some(camera) = self
            .files
            .saved_camera(document)
            .map_err(|cause| cause.to_string())?
        {
            return Ok(Some(camera));
        }
        Ok(self.part_view_fallback_camera(document))
    }

    fn part_view_fallback_camera(
        &self,
        document: u64,
    ) -> Option<oblikovati_persistence::package::SavedDocumentCamera> {
        let session = self.files.workspace().session(document).ok()?;
        let cam = session.snapshot().part_design_views.as_ref()?.active()?.camera()?;
        oblikovati_persistence::package::SavedDocumentCamera::from_part_view_camera(cam).ok()
    }
}
