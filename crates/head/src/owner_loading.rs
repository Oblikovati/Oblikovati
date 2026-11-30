// SPDX-License-Identifier: GPL-2.0-only
//! Document-loading progress modal lifecycle on the desktop owner.
use super::*;
use oblikovati_gui::GuiDocumentLoadingState;
use std::path::Path;

#[derive(Clone, Debug)]
pub(super) struct DocumentLoadingOverlay {
    filename: String,
    progress: f32,
    detail: String,
    modal_frame_shown: bool,
}

impl DocumentLoadingOverlay {
    pub(super) fn for_path(path: &str) -> Self {
        let filename = Path::new(path)
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .unwrap_or(path)
            .to_owned();
        Self {
            filename,
            progress: 0.35,
            detail: "Evaluating model...".into(),
            modal_frame_shown: false,
        }
    }

    pub(super) fn to_gui(&self) -> GuiDocumentLoadingState {
        GuiDocumentLoadingState::new(self.filename.clone(), self.progress, self.detail.clone())
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn begin_document_loading(&mut self, path: &str) {
        self.document_loading = Some(DocumentLoadingOverlay::for_path(path));
    }

    pub(super) fn gui_document_loading(&self) -> Option<GuiDocumentLoadingState> {
        self.document_loading
            .as_ref()
            .map(DocumentLoadingOverlay::to_gui)
    }

    pub(super) fn defer_scene_for_loading_frame(&mut self) -> bool {
        let Some(loading) = self.document_loading.as_mut() else {
            return false;
        };
        if loading.modal_frame_shown {
            return false;
        }
        loading.modal_frame_shown = true;
        true
    }

    pub(super) fn clear_document_loading_overlay(&mut self) {
        self.document_loading = None;
    }

    pub(super) fn close_blockers(&self) -> Result<Vec<u64>, String> {
        let workspace = self.files.workspace();
        let mut blocked = Vec::new();
        for id in workspace.documents() {
            let session = workspace.session(*id).map_err(|e| e.to_string())?;
            let dirty = workspace.needs_save(*id).map_err(|e| e.to_string())?;
            if self.files.path(*id).is_err() || dirty || session.in_transaction() {
                blocked.push(*id);
            }
        }
        Ok(blocked)
    }
}
