// SPDX-License-Identifier: GPL-2.0-only
//! Resolve document identity before its session recomputes named geometry.
use super::*;

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileWorkspace<O, W, F> {
    /// Ensure a document has current policy-scoped feature boundaries.
    ///
    /// # Example
    /// ```no_run
    /// fn ensure<O: oblikovati_session::TransactionObserver, W: oblikovati_session::workspace::WorkspaceObserver, F: oblikovati_persistence::file_access::DocumentFiles>(files: &mut oblikovati_session::files::FileWorkspace<O, W, F>) { let _ = files.ensure_owned_checkpoints(1, None, &mut 0); }
    /// ```
    pub fn ensure_owned_checkpoints(
        &mut self,
        document: u64,
        policy: Option<oblikovati_martensite::PrismResolutionPolicy>,
        attempts: &mut u64,
    ) -> Result<(), String> {
        self.run_owned_part_op(document, policy, |mut cmds, guid, policy| {
            cmds.ensure_owned_checkpoints(guid, policy, attempts)
        })
    }
    /// Recompute a document's owned named part under the supplied policy.
    ///
    /// # Example
    /// ```no_run
    /// fn recompute<O: oblikovati_session::TransactionObserver, W: oblikovati_session::workspace::WorkspaceObserver, F: oblikovati_persistence::file_access::DocumentFiles>(files: &mut oblikovati_session::files::FileWorkspace<O, W, F>) { let _ = files.recompute_owned_part(1, None, &mut 0); }
    /// ```
    pub fn recompute_owned_part(
        &mut self,
        document: u64,
        policy: Option<oblikovati_martensite::PrismResolutionPolicy>,
        attempts: &mut u64,
    ) -> Result<(), String> {
        self.run_owned_part_op(document, policy, |mut cmds, guid, policy| {
            cmds.recompute_owned_part(guid, policy, attempts)
        })
    }
    fn run_owned_part_op(
        &mut self,
        document: u64,
        policy: Option<oblikovati_martensite::PrismResolutionPolicy>,
        op: impl FnOnce(
            crate::workspace::SessionCommands<'_, O>,
            oblikovati_model::identity::DocumentGuid,
            Option<oblikovati_martensite::PrismResolutionPolicy>,
        ) -> Result<(), String>,
    ) -> Result<(), String> {
        self.sync_derived_sources(document, &[])?;
        let (guid, policy) = self.named_part_identity(document, policy)?;
        let commands = self.commands(document).map_err(|error| error.to_string())?;
        op(commands, guid, policy)
    }
    fn named_part_identity(
        &self,
        document: u64,
        policy: Option<oblikovati_martensite::PrismResolutionPolicy>,
    ) -> Result<
        (
            oblikovati_model::identity::DocumentGuid,
            Option<oblikovati_martensite::PrismResolutionPolicy>,
        ),
        String,
    > {
        let policy = policy.map(|value| value.validate()).transpose()?;
        let guid = self
            .workspace
            .identity(document)
            .map_err(|error| error.to_string())?
            .internal_name;
        Ok((guid, policy))
    }
}
