// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use oblikovati_model::history::DocumentSnapshotTarget;

impl<O: TransactionObserver, W: WorkspaceObserver> WorkspaceSession<O, W> {
    /// Copy current committed recipe state without changing the source's saved baseline.
    ///
    /// # Example
    /// ```no_run
    /// fn f<O: oblikovati_session::TransactionObserver, W: oblikovati_session::workspace::WorkspaceObserver, T: oblikovati_model::history::DocumentSnapshotTarget>(ws: &oblikovati_session::workspace::WorkspaceSession<O, W>, guids: &mut dyn oblikovati_model::identity::GuidSource, target: &mut T) { let _ = ws.save_copy(1, "0.170.0", guids, target); }
    /// ```
    pub fn save_copy<T: DocumentSnapshotTarget>(
        &self,
        id: u64,
        version: &str,
        source: &mut dyn GuidSource,
        target: &mut T,
    ) -> Result<FileIdentity, WorkspaceSaveError<T::Failure>> {
        let snapshot = self.save_snapshot(id)?;
        let digest = self.prepare_snapshot_target(id, &snapshot, target)?;
        self.identities
            .save_copy(id, digest, version, source, target)
            .map_err(WorkspaceSaveError::Save)
    }
}
