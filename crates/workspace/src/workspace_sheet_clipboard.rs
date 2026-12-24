// SPDX-License-Identifier: GPL-2.0-only
//! Copy a sheet of a drawing, and paste it in the same drawing or in a different one (#4427).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// Keep a copy of a sheet as it is now. A later change of the drawing does not change the copy.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(workspace.copy_drawing_sheet(missing, 0).is_err());
    /// ```
    pub fn copy_drawing_sheet(
        &mut self,
        id: DocumentId,
        sheet: usize,
    ) -> Result<(), WorkspaceError> {
        let drawing = self.state.require_drawing(id)?.document();
        let count = drawing.sheets().len();
        if sheet >= count {
            let reason = format!("copy sheet {sheet}: expected one of {count} sheets");
            return Err(WorkspaceError::NotFound(reason));
        }
        self.state.copied_sheet = Some((drawing.clone(), sheet));
        Ok(())
    }

    /// Keep the paper, the border, and the title block of a sheet as a named format, and return the
    /// name of the format. The format of a sheet replaces its older format.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(workspace.create_sheet_format(missing, 0).is_err());
    /// ```
    pub fn create_sheet_format(
        &mut self,
        id: DocumentId,
        sheet: usize,
    ) -> Result<String, WorkspaceError> {
        let (name, _) = self
            .state
            .edit_drawing(id, "Create Sheet Format", |drawing| {
                let source = drawing.sheets().get(sheet);
                let name =
                    source.map_or_else(String::new, |sheet| format!("{} Format", sheet.name));
                let made = drawing.create_sheet_format_from_sheet(sheet, &name);
                made.map_err(|cause| {
                    crate::workspace_tool_commit::domain_err("sheet format", cause.to_string())
                })?;
                Ok(name)
            })?;
        Ok(name)
    }

    /// Paste the copied sheet as one undo step, and return the name of the new sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let drawing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(workspace.paste_drawing_sheet(drawing).is_err(), "no sheet was copied");
    /// ```
    pub fn paste_drawing_sheet(&mut self, id: DocumentId) -> Result<String, WorkspaceError> {
        let nothing = || WorkspaceError::Invalid("paste sheet: expected a copied sheet".into());
        let (from, sheet) = self.state.copied_sheet.clone().ok_or_else(nothing)?;
        let (name, _) = self.state.edit_drawing(id, "Paste Sheet", |drawing| {
            let pasted = drawing.paste_sheet_from(&from, sheet);
            let index = pasted.map_err(|cause| {
                crate::workspace_tool_commit::domain_err("paste sheet", cause.to_string())
            })?;
            Ok(drawing.sheets()[index].name.clone())
        })?;
        Ok(name)
    }
}
