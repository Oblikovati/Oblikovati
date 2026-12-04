// SPDX-License-Identifier: GPL-2.0-only
//! Body command/query and transient B-Rep routing for `FileContext` (#4217).
use super::*;

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileContext<'_, O, W, F> {
    pub(super) fn body_or_brep_command(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Option<Vec<u8>>, Error> {
        if crate::BODY_COMMAND_METHODS.contains(&method) {
            return crate::body_commands::apply(
                self.files,
                &mut self.part_topology,
                method,
                request,
            )
            .map(Some);
        }
        if crate::BODY_QUERY_METHODS.contains(&method) {
            return crate::part_topology::query(
                self.files,
                &mut self.part_topology,
                method,
                request,
            )
            .map(Some);
        }
        if crate::BODY_EXTENDED_QUERY_METHODS.contains(&method) {
            return crate::body_queries::query(
                self.files,
                &mut self.part_update,
                &mut self.part_topology,
                &mut self.facet_cache,
                method,
                request,
            )
            .map(Some);
        }
        if crate::SURFACE_QUERY_METHODS.contains(&method) {
            return crate::surface_queries::query(
                self.files,
                &mut self.part_update,
                &mut self.part_topology,
                method,
                request,
            )
            .map(Some);
        }
        if crate::BREP_METHODS.contains(&method) {
            return crate::brep_host::apply(
                self.files,
                &mut self.part_update,
                &mut self.part_topology,
                &mut self.transient_brep,
                method,
                request,
            )
            .map(Some);
        }
        Ok(None)
    }
}
