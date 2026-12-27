// SPDX-License-Identifier: GPL-2.0-only
//! The body rows that the desktop shows for a part.
use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_api::wire::BodyInfo;
use oblikovati_foundation::DocumentId;
use oblikovati_part::PartFeatureSlice;

impl<F: DocumentFiles> Workspace<F> {
    /// The rows of `body.list` for an open part, without the keys of the faces and edges.
    ///
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// let _ = ws.part_body_rows(oblikovati_foundation::DocumentId::new(1).unwrap());
    /// ```
    pub fn part_body_rows(&mut self, id: DocumentId) -> Result<Vec<BodyInfo>, WorkspaceError> {
        let evaluated = self.evaluate_part(id)?;
        let part = self.state.require_part(id)?.document();
        Ok(PartFeatureSlice::body_rows(part, &evaluated)?)
    }
}
