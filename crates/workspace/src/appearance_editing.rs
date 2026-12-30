// SPDX-License-Identifier: GPL-2.0-only
//! Create, copy and edit the appearances of the active document (#4429). The workspace keeps the
//! open edit, thus a host needs only the neutral form of it.

use crate::{host::commit_document_assets, workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_assets::{AppearanceDraft, AssignmentReference, DocumentAssets, SurfaceDefinition};
use oblikovati_command_core::{AppearanceEditing, AppearanceRow};
use oblikovati_foundation::{DocumentId, ReferenceEnvelope};
use oblikovati_storage::DocumentFiles;

/// The open edit and the document that owns the appearance.
pub(crate) struct AppearanceEdit {
    document: DocumentId,
    draft: AppearanceDraft,
}

impl WorkspaceState {
    fn appearance_assets(&self) -> Result<(DocumentId, DocumentAssets), String> {
        let document = self.active_document();
        let document = document.ok_or("appearance: expected an open document, got none")?;
        let assets = document.assets().ok_or_else(|| {
            format!(
                "appearance: expected a part or an assembly, got {:?}",
                document.kind()
            )
        })?;
        Ok((document.id(), assets.clone()))
    }

    /// Change the assets of the active document as one undo step.
    pub(crate) fn change_appearances<R>(
        &mut self,
        label: &str,
        change: impl FnOnce(&mut DocumentAssets) -> Result<R, String>,
    ) -> Result<R, String> {
        let (id, mut assets) = self.appearance_assets()?;
        let answer = change(&mut assets)?;
        commit_document_assets(self, id, assets, label).map_err(|cause| cause.0)?;
        Ok(answer)
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// The kinds of appearances that a user can create; Generic is first.
    ///
    /// # Example
    /// ```
    /// type Workspace = oblikovati_workspace::Workspace<oblikovati_workspace::MemoryDocumentFiles>;
    /// assert_eq!(Workspace::appearance_kinds()[0], "Generic");
    /// ```
    pub fn appearance_kinds() -> Vec<&'static str> {
        SurfaceDefinition::kinds().collect()
    }

    /// The appearances of the active document; a document without assets has none.
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.document_appearances().unwrap().is_empty());
    /// ```
    pub fn document_appearances(&self) -> Result<Vec<AppearanceRow>, String> {
        let assets = self.active_document().and_then(|it| it.assets());
        assets.map_or_else(|| Ok(Vec::new()), DocumentAssets::appearance_rows)
    }

    /// The appearances of the project library and of the supplied library.
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(!ws.library_appearances().is_empty());
    /// ```
    pub fn library_appearances(&self) -> Vec<AppearanceRow> {
        let known = self.preferences();
        known.project_assets.appearance_rows(&known.builtin_assets)
    }

    /// Add an appearance of a kind to the active document as one undo step; the answer is its
    /// identity.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.create_appearance("Metal").is_err(), "no document is open");
    /// ```
    pub fn create_appearance(&mut self, kind: &str) -> Result<String, String> {
        let change = |assets: &mut DocumentAssets| assets.create_appearance(kind);
        self.state.change_appearances("Create Appearance", change)
    }

    /// Add a copy of a document appearance as one undo step; the answer is its identity.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.duplicate_appearance("custom-steel", true).is_err(), "no document is open");
    /// ```
    pub fn duplicate_appearance(&mut self, id: &str, as_generic: bool) -> Result<String, String> {
        let change = |assets: &mut DocumentAssets| assets.duplicate_appearance(id, as_generic);
        self.state
            .change_appearances("Duplicate Appearance", change)
    }

    /// Open the edit of a document appearance; an edit that was open is dropped.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.open_appearance_edit("custom-steel").is_err(), "no document is open");
    /// ```
    pub fn open_appearance_edit(&mut self, id: &str) -> Result<(), String> {
        let (document, assets) = self.state.appearance_assets()?;
        let draft = AppearanceDraft::open(&assets, id)?;
        self.state.aux.appearance_edit = Some(AppearanceEdit { document, draft });
        Ok(())
    }

    /// The identity and the form of the open edit; `None` when the active document has none.
    ///
    /// # Example
    /// ```
    /// let ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.appearance_edit().is_none());
    /// ```
    pub fn appearance_edit(&self) -> Option<(&str, &dyn AppearanceEditing)> {
        let active = self.active_document_id();
        let edit = self.state.aux.appearance_edit.as_ref();
        let edit = edit.filter(|edit| Some(edit.document) == active)?;
        Some((edit.draft.id(), &edit.draft))
    }

    /// The form of the open edit for a change.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.appearance_edit_mut().is_err());
    /// ```
    pub fn appearance_edit_mut(&mut self) -> Result<&mut dyn AppearanceEditing, String> {
        let active = self.active_document_id();
        let edit = self.state.aux.appearance_edit.as_mut();
        let edit = edit.filter(|edit| Some(edit.document) == active);
        let edit = edit.ok_or("appearance: expected an open edit in the active document")?;
        Ok(&mut edit.draft)
    }

    /// Write the open edit into its document as one undo step. The edit stays open.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.apply_appearance_edit().is_err());
    /// ```
    pub fn apply_appearance_edit(&mut self) -> Result<(), String> {
        let edit = self.state.aux.appearance_edit.take();
        let mut edit = edit.ok_or("appearance: expected an open edit, got none")?;
        let change = |assets: &mut DocumentAssets| edit.draft.apply(assets);
        let done = self.state.change_appearances("Edit Appearance", change);
        self.state.aux.appearance_edit = Some(edit);
        done
    }

    /// Drop the open edit and its changes.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// ws.close_appearance_edit();
    /// ```
    pub fn close_appearance_edit(&mut self) {
        self.state.aux.appearance_edit = None;
    }

    /// Clear a body's appearance override so it inherits the part appearance (`As Part`).
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.clear_body_appearance("00").is_err(), "no document is open");
    /// ```
    pub fn clear_body_appearance(&mut self, body_key: &str) -> Result<(), String> {
        let reference = canonical_body_reference(body_key)?;
        self.state
            .change_appearances("Clear Body Appearance", |assets| {
                assets.assignments.set_body_appearance(&reference, "")
            })
    }
}

pub(crate) fn canonical_body_reference(key: &str) -> Result<AssignmentReference, String> {
    if !key.len().is_multiple_of(2) || !key.is_ascii() {
        return Err(format!("body key {key:?}: expected even ASCII hex"));
    }
    let bytes: Vec<u8> = (0..key.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&key[i..i + 2], 16)
                .map_err(|_| format!("body key {key:?}: invalid hex byte"))
        })
        .collect::<Result<_, _>>()?;
    let canonical = ReferenceEnvelope::decode(&bytes)
        .and_then(|env| env.encode_current())
        .map_err(|cause| cause.to_string())?;
    let encoded: String = canonical.iter().map(|b| format!("{b:02x}")).collect();
    AssignmentReference::new(&encoded, vec![])
}
