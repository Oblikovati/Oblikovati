// SPDX-License-Identifier: GPL-2.0-only

//! The choice of the user about a dimension that over-constrains the open sketch (#4308).
//!
//! With the document setting "warn", the document refuses such a dimension. The refused tool stays
//! here until the user makes the dimension driven, or until another sketch tool finishes.

use crate::{
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{PanelValues, commit_with},
};
use oblikovati_api::types::OVER_CONSTRAINED_APPLY_DRIVEN;
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;

/// A finished tool that the document refused.
#[derive(Clone, Debug)]
pub(crate) struct RefusedDimension {
    pub(crate) document: DocumentId,
    pub(crate) command: String,
    pub(crate) values: PanelValues,
}

impl<F: DocumentFiles> Workspace<F> {
    /// True while the user can make the last refused dimension driven.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).has_refused_dimension());
    /// ```
    pub fn has_refused_dimension(&self) -> bool {
        let refused = self.state.session_scalars.sketch.refused_dimension.as_ref();
        refused.is_some_and(|refused| Some(refused.document) == self.active_document_id())
    }

    /// Do the refused tool again, with a driven dimension for each size that over-constrains the
    /// sketch. Returns the name of the undo step.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.make_refused_dimension_driven().is_err());
    /// ```
    pub fn make_refused_dimension_driven(&mut self) -> Result<String, WorkspaceError> {
        let refused = self.take_active_refused_dimension()?;
        let tool = (refused.command.as_str(), &refused.values);
        let done = self.state.on_sketch_owner(refused.document, |state| {
            commit_with(state, refused.document, tool, OVER_CONSTRAINED_APPLY_DRIVEN)
        })?;
        done.unwrap_or_else(|| {
            Err(WorkspaceError::Invalid(format!(
                "driven dimension: expected a sketch tool, got {:?}",
                refused.command
            )))
        })
    }

    fn take_active_refused_dimension(&mut self) -> Result<RefusedDimension, WorkspaceError> {
        let active = self.active_document_id();
        self.state
            .session_scalars
            .sketch
            .refused_dimension
            .take()
            .filter(|r| Some(r.document) == active)
            .ok_or_else(|| {
                WorkspaceError::Invalid(
                    "driven dimension: expected a refused dimension of the active document, got none"
                        .into(),
                )
            })
    }
}
