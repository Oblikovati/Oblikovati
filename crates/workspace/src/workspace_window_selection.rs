// SPDX-License-Identifier: GPL-2.0-only
//! The selection that a person makes in the window is the selection that add-ins read (#4429).

use crate::{DocumentFiles, Workspace, selection::SelectionItem, workspace_state::WorkspaceState};

impl WorkspaceState {
    pub(crate) fn replace_selection(&mut self, items: impl IntoIterator<Item = SelectionItem>) {
        self.selection.clear();
        for item in items {
            self.selection.add(item);
        }
        self.tell_selection_change();
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// Make `items` of the active document the selection; the answer tells about a change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// // Without an open document there is nothing to select.
    /// assert!(!ws.show_window_selection(&["face:1".into()]));
    /// ```
    pub fn show_window_selection(&mut self, items: &[String]) -> bool {
        let Some(document) = self.active_document_id() else {
            return false;
        };
        let items = items.iter().cloned();
        let items: Vec<_> = items
            .map(|text| SelectionItem::from_text(document, text))
            .collect();
        // The window tells its selection after each click; add-ins hear only about a change.
        if self.state.selection.items() == items {
            return false;
        }
        self.state.replace_selection(items);
        true
    }
}
