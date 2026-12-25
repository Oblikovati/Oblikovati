// SPDX-License-Identifier: GPL-2.0-only
//! The components that the user selects in the window, for `model.selection` (#4378).
//!
//! The window kept its selection for itself, thus an add-in read an empty selection.

use crate::{
    DocumentFiles, Workspace,
    selection::{SelectionItem, SelectionKind},
    workspace_component_pick::COMPONENT,
};
use oblikovati_foundation::DocumentId;

impl<F: DocumentFiles> Workspace<F> {
    /// Replace the selected items of an assembly with those of the window.
    ///
    /// The selection of another document and of an open sketch stays. The same items again tell no change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentKind;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let assembly = ws.new_document(DocumentKind::Assembly).unwrap();
    /// assert!(ws.share_window_selection(assembly, &["occurrence/1".into()]));
    /// assert!(!ws.share_window_selection(assembly, &["occurrence/1".into()]));
    /// ```
    pub fn share_window_selection(&mut self, assembly: DocumentId, items: &[String]) -> bool {
        let rows = items.iter().map(|item| selected_row(assembly, item));
        self.state.replace_selection(assembly, rows.collect())
    }
}

fn selected_row(document: DocumentId, item: &str) -> SelectionItem {
    let kind = if item.starts_with(COMPONENT) {
        SelectionKind::Occurrence
    } else {
        SelectionKind::Any
    };
    SelectionItem {
        document,
        kind,
        reference_key: item.to_owned(),
        label: item.to_owned(),
    }
}
