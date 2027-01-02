// SPDX-License-Identifier: GPL-2.0-only
//! The Curvature Comb command on the selected sketch curves (#4424).
use crate::{selection::SelectionKind, types::WorkspaceError, workspace::Workspace};
use oblikovati_command_core::CurvatureCombLook;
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
        let no_part = || comb_refuse("expected an active part");
        let document = self.state.active_document_id().ok_or_else(no_part)?;
        let curves = self.selected_curves(document);
        let part = self
            .state
            .documents
            .get_mut(&document)
            .and_then(|open| open.as_part_mut())
            .ok_or_else(no_part)?;
        if curves.is_empty() {
            return clear_part_combs(part);
        }
        toggle_selected_combs(part, &curves)
    }
}

fn toggle_selected_combs(
    part: &mut crate::session::DocumentSession<oblikovati_part::PartDocument>,
    curves: &[oblikovati_sketch::SketchEntityId],
) -> Result<String, WorkspaceError> {
    let mut shown = Ok(false);
    part.sync_derived_in_place(|part| shown = part.toggle_curvature_combs(curves));
    let shown = shown.map_err(|c| WorkspaceError::Invalid(c.to_string()))?;
    let state = if shown { "on" } else { "off" };
    Ok(format!(
        "Curvature comb on {} curve(s): {state}",
        curves.len()
    ))
}

fn comb_refuse(text: &str) -> WorkspaceError {
    WorkspaceError::Invalid(format!("curvature comb: {text}"))
}

fn clear_part_combs(
    part: &mut crate::session::DocumentSession<oblikovati_part::PartDocument>,
) -> Result<String, WorkspaceError> {
    if part.document().curvature_combs().is_empty() {
        return Err(comb_refuse("expected a selected sketch curve"));
    }
    part.sync_derived_in_place(|part| part.clear_curvature_combs());
    Ok("Curvature combs: off".into())
}

impl<F: DocumentFiles> Workspace<F> {
    /// The density and the height of the combs of the active part; `None` without a part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.curvature_comb_look().is_none());
    /// ```
    pub fn curvature_comb_look(&self) -> Option<CurvatureCombLook> {
        let document = self.state.active_document_id()?;
        let part = self.state.documents.get(&document)?.as_part()?;
        Some(part.document().curvature_comb_look())
    }

    /// Draw the combs of the active part with a different density and height. Undo has no step
    /// for it, because the model does not change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.set_curvature_comb_look(Default::default()).is_err());
    /// ```
    pub fn set_curvature_comb_look(
        &mut self,
        look: CurvatureCombLook,
    ) -> Result<(), WorkspaceError> {
        let document = self.state.active_document_id();
        let open = document.and_then(|id| self.state.documents.get_mut(&id));
        let part = open.and_then(|open| open.as_part_mut()).ok_or_else(|| {
            let text = format!("curvature settings {look:?}: expected an active part");
            WorkspaceError::Invalid(text)
        })?;
        part.sync_derived_in_place(|part| part.set_curvature_comb_look(look));
        Ok(())
    }

    /// Whether all selected curves show their combs. `None` without a selection, and when one of
    /// the selected items cannot have a comb.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.selected_curves_show_combs(), None);
    /// ```
    pub fn selected_curves_show_combs(&self) -> Option<bool> {
        let document = self.state.active_document_id()?;
        let geometry = self.edited_geometry()?;
        let curves = self.selected_curves(document);
        if curves.is_empty() || !curves.iter().all(|id| geometry.has_curvature(*id)) {
            return None;
        }
        let part = self.state.documents.get(&document)?.as_part()?;
        let combs = part.document().curvature_combs();
        Some(curves.iter().all(|id| combs.contains(id)))
    }

    /// True when the active sketch selection contains only open curves (e.g. arcs or lines) (#4430).
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.selected_curves_can_close_loop());
    /// ```
    pub fn selected_curves_can_close_loop(&self) -> bool {
        let Some(document) = self.state.active_document_id() else {
            return false;
        };
        let Some(geometry) = self.edited_geometry() else {
            return false;
        };
        let curves = self.selected_curves(document);
        !curves.is_empty() && curves.iter().all(|id| geometry.is_open_curve(*id))
    }

    /// Saved `(start_angle, font, stretch)` fields of the selected or most recent sketch text (#4430).
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.sketch_text_saved_fields(), None);
    /// ```
    pub fn sketch_text_saved_fields(&self) -> Option<(String, String, String)> {
        let document = self.state.active_document_id()?;
        let geometry = self.edited_geometry()?;
        let selected = self.selected_curves(document);
        geometry.saved_text_fields(&selected)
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
