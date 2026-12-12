// SPDX-License-Identifier: GPL-2.0-only
//! Resolve sketch inspection from the current part owner when faces are inputs.
use super::*;
impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileContext<'_, O, W, F> {
    pub(super) fn sketch_inspection_query(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let document = crate::sketches::owner::active_sketch_host(self.files)?;
        let needs_part_datums = {
            let snapshot = self
                .files
                .workspace()
                .session(document)
                .map_err(|error| Error(error.to_string()))?
                .snapshot();
            crate::requires_part_replay(snapshot)
                && (self.part_update.is_some() || self.part_topology.is_some())
                && crate::sketches::inspection::query_reads_work_geometry(
                    snapshot, method, request,
                )?
        };
        let datums = if needs_part_datums {
            let owner: &mut dyn crate::PartUpdateAccess<O, W, F> =
                match self.part_update.as_deref_mut() {
                    Some(owner) => owner,
                    None => self.part_topology.as_deref_mut().ok_or_else(|| {
                        Error(format!(
                            "document {document} sketch query: expected a part replay owner"
                        ))
                    })?,
                };
            Some(
                owner
                    .datum_evaluation(self.files, document)
                    .map_err(Error)?,
            )
        } else {
            None
        };
        let workspace = self.files.workspace();
        let editing = self
            .aux
            .sketch_edit
            .as_ref()
            .and_then(|edit| edit.current(workspace));
        let focused = self
            .aux
            .sketch_edit
            .as_ref()
            .and_then(|edit| edit.focused_identity(workspace));
        let editing = crate::file_queries::pending_sketch_edit(workspace, editing, focused);
        let session = workspace
            .session(document)
            .map_err(|error| Error(error.to_string()))?;
        crate::sketches::inspection::query_session(
            session,
            document,
            method,
            request,
            editing,
            datums.as_ref(),
        )
    }
}
