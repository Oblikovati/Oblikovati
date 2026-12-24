// SPDX-License-Identifier: GPL-2.0-only
//! One transaction path for all parameter edits, from the API and from the Parameters editor.

use crate::{
    DocumentFiles, OpenDocument, Workspace, session::DocumentSession,
    workspace_state::WorkspaceState,
};
use oblikovati_api::Error;
use oblikovati_foundation::{Document, DomainError};
use oblikovati_parameters::ParameterSheet;

impl<F: DocumentFiles> Workspace<F> {
    /// Change the parameters of the active document in one undo step. The second argument of
    /// `edit` is the last used identity; increase it by one for each new parameter.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let refused = workspace.edit_parameters("Rename", |_, _| Ok(()));
    /// assert!(refused.unwrap_err().contains("no active document"));
    /// ```
    pub fn edit_parameters(
        &mut self,
        label: &str,
        edit: impl FnOnce(&mut ParameterSheet, &mut u64) -> Result<(), String>,
    ) -> Result<(), String> {
        self.state
            .edit_active_parameters(label, |sheet, last_id| edit(sheet, last_id).map_err(Error))
            .map_err(|cause| cause.0)
    }
}

impl WorkspaceState {
    pub(crate) fn edit_active_parameters<T>(
        &mut self,
        label: &str,
        edit: impl FnOnce(&mut ParameterSheet, &mut u64) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let id = self
            .active_document_id()
            .ok_or_else(|| Error(format!("{label}: no active document")))?;
        let document = self
            .document_mut(id)
            .ok_or_else(|| Error("active document missing".into()))?;
        let kind = document.kind();
        let (reply, generation) = edit_sheet(document, label, edit)?;
        self.after_document_mutated(id, kind, generation)
            .map_err(|cause| Error(cause.to_string()))?;
        Ok(reply)
    }
}

pub(crate) fn edit_sheet<T>(
    document: &mut OpenDocument,
    label: &str,
    edit: impl FnOnce(&mut ParameterSheet, &mut u64) -> Result<T, Error>,
) -> Result<(T, Option<u64>), Error> {
    let Some(mut sheet) = document.parameters().cloned() else {
        return Err(Error(format!("{label}: drawings do not own parameters")));
    };
    let mut last_id = last_identity(document);
    let reply = edit(&mut sheet, &mut last_id)?;
    let generation = match document {
        OpenDocument::Part(session) => store(session, label, last_id, |part| {
            part.replace_parameters(sheet)
        }),
        OpenDocument::Assembly(session) => store(session, label, last_id, |assembly| {
            *assembly.parameters_mut() = sheet;
            Ok(())
        }),
        OpenDocument::Presentation(session) => store(session, label, last_id, |presentation| {
            *presentation.parameters_mut() = sheet;
            Ok(())
        }),
        OpenDocument::Drawing(_) => Ok(None),
    };
    Ok((reply, generation.map_err(|cause| Error(cause.to_string()))?))
}

fn last_identity(document: &OpenDocument) -> u64 {
    let base = match document {
        OpenDocument::Part(session) => session.document().base(),
        OpenDocument::Assembly(session) => session.document().base(),
        OpenDocument::Drawing(session) => session.document().base(),
        OpenDocument::Presentation(session) => session.document().base(),
    };
    base.reservations().high_water()
}

fn store<D: Document>(
    session: &mut DocumentSession<D>,
    label: &str,
    last_id: u64,
    replace: impl FnOnce(&mut D) -> Result<(), DomainError>,
) -> Result<Option<u64>, DomainError> {
    let ((), generation) = session.edit_atomic(label, |document| {
        while document.base().reservations().high_water() < last_id {
            document.base_mut().reservations_mut().allocate()?;
        }
        replace(document)
    })?;
    Ok(generation)
}
