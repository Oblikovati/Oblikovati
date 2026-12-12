// SPDX-License-Identifier: GPL-2.0-only
//! Body command/query and transient B-Rep routing for `FileContext` (#4217).
use super::*;

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileContext<'_, O, W, F> {
    pub(super) fn list_bodies_enriched(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let reply =
            crate::part_topology::query(self.files, &mut self.part_topology, method, request)?;
        if let Ok(doc_id) = crate::part_owner::active_part(self.files)
            && let Ok(mut list) = decode::<BodyListResult>(method, &reply)
            && let Some(bodies) = list.bodies.as_mut()
        {
            let mut changed = false;
            for body in bodies {
                if let Some(cid) = self
                    .aux
                    .unified_ux
                    .as_ref()
                    .collection_id_for_body(doc_id, &body.key)
                {
                    body.collection_id = cid.to_string();
                    changed = true;
                }
            }
            if changed {
                return encode(&list);
            }
        }
        Ok(reply)
    }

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
            if method == METHOD_BODY_LIST {
                return self.list_bodies_enriched(method, request).map(Some);
            }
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
                &mut self.aux.facet_cache,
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
                &mut self.aux.transient_brep,
                method,
                request,
            )
            .map(Some);
        }
        Ok(None)
    }
}
