// SPDX-License-Identifier: GPL-2.0-only
//! The Curvature Comb command on the selected sketch curves (#4424).
use crate::{selection::SelectionKind, types::WorkspaceError, workspace::Workspace};
use oblikovati_sketch::SketchEntityId;
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// Show or hide the curvature combs of the selected sketch curves. Without a selected curve,
    /// the command hides all combs. The result is the text for the user.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.toggle_curvature_combs().is_err());
    /// ```
    pub fn toggle_curvature_combs(&mut self) -> Result<String, WorkspaceError> {
        let refuse = |text: &str| WorkspaceError::Invalid(format!("curvature comb: {text}"));
        let no_part = || refuse("expected an active part");
        let document = self.state.active_document_id().ok_or_else(no_part)?;
        let curves = self.selected_curves(document);
        let part = self.state.documents.get_mut(&document);
        let part = part.and_then(|open| open.as_part_mut());
        let part = part.ok_or_else(no_part)?;
        if curves.is_empty() {
            if part.document().curvature_combs().is_empty() {
                return Err(refuse("expected a selected sketch curve"));
            }
            part.sync_derived_in_place(|part| part.clear_curvature_combs());
            return Ok("Curvature combs: off".into());
        }
        let mut shown = Ok(false);
        part.sync_derived_in_place(|part| shown = part.toggle_curvature_combs(&curves));
        let shown = shown.map_err(|cause| WorkspaceError::Invalid(cause.to_string()))?;
        let state = if shown { "on" } else { "off" };
        Ok(format!(
            "Curvature comb on {} curve(s): {state}",
            curves.len()
        ))
    }

    fn selected_curves(&self, document: oblikovati_foundation::DocumentId) -> Vec<SketchEntityId> {
        let items = self.state.selection.items().iter();
        let items = items
            .filter(|item| item.document == document && item.kind == SelectionKind::SketchEntity);
        let entity = |key: &str| key.split_once("/entity/")?.1.parse().ok();
        items
            .filter_map(|item| entity(&item.reference_key).map(SketchEntityId))
            .collect()
    }
}
