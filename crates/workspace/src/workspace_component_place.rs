// SPDX-License-Identifier: GPL-2.0-only
//! The document that the Place Component command puts in the assembly in front (#4433).

use crate::{
    types::WorkspaceError, workspace::Workspace, workspace_assembly_resolve::open_component_path,
};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;

type Segments = Vec<[[f64; 3]; 2]>;

impl<F: DocumentFiles> Workspace<F> {
    /// Open the file of a component behind the assembly in front, or find its open document. A
    /// file that the assembly cannot use is refused, and it does not stay open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.open_component_file("/parts/Bolt.opd").is_err(), "no assembly is open");
    /// ```
    pub fn open_component_file(&mut self, path: &str) -> Result<DocumentId, WorkspaceError> {
        let assembly = self.active_assembly().ok_or_else(|| {
            WorkspaceError::Invalid(format!("place {path:?}: expected an assembly in front"))
        })?;
        open_component_path(self, assembly, path, "Place Component")
    }

    /// The borders of the bodies of an open part, or of all parts of an open assembly.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(ws.document_outline(missing).is_err());
    /// ```
    pub fn document_outline(&mut self, id: DocumentId) -> Result<Segments, WorkspaceError> {
        let document = self.document(id);
        if document.is_some_and(|document| document.as_assembly().is_some()) {
            return self.assembly_outline(id);
        }
        let (evaluated, part) = self.part_with_result(id)?;
        let mut lines = Segments::new();
        for index in 0..evaluated.body_count() {
            lines.extend(evaluated.item_outline(part, &format!("body/{index}"))?);
        }
        Ok(lines)
    }

    fn assembly_outline(&mut self, id: DocumentId) -> Result<Segments, WorkspaceError> {
        let shown = self.shown_components_of(id)?;
        let mut lines = Segments::new();
        for placed in &shown {
            lines.extend(self.outline_below(id, placed, None)?);
        }
        Ok(lines)
    }
}
