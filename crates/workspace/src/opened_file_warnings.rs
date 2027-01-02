// SPDX-License-Identifier: GPL-2.0-only
//! The warnings about a file that opened with a different result than before (#4405).

use crate::{OpenDocument, workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_storage::DocumentFiles;

/// The name of the file, or of the document when it has no file yet.
fn file_name(document: &OpenDocument) -> String {
    let path = document.path().map(|path| path.display().to_string());
    path.unwrap_or_else(|| document.display_name().to_owned())
}

impl WorkspaceState {
    /// Put a warning in the message center for each form of the file that got a new shape.
    pub(crate) fn warn_about_opened(&mut self, document: &OpenDocument) {
        let Some(part) = document.as_part() else {
            return;
        };
        let forms = part.document().replaced_forms().iter();
        let warnings = forms.map(|form| form.message()).collect();
        let panels = &mut self.wire_extensions.panels;
        panels.warn_about_file(file_name(document), warnings);
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// The warnings about the opened files that the window did not show yet; it shows them one
    /// time. The message center keeps them for the Error Log.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.take_file_warnings().is_empty());
    /// ```
    pub fn take_file_warnings(&mut self) -> Vec<String> {
        self.state.wire_extensions.panels.take_file_warnings()
    }
}
