// SPDX-License-Identifier: GPL-2.0-only
//! Direct dispatch for high-frequency API calls to avoid linear method-table scans.
use super::*;

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> FileContext<'_, O, W, F> {
    pub(super) fn hot_dispatch(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        match method {
            METHOD_PARAMETERS_SET => Some(command_owner::edit(self.files, method, request)),
            METHOD_SKETCH_SOLVE => Some(crate::sketches::solve_command(self.files, request)),
            METHOD_SKETCH_PROFILES => {
                let policy = self.extrusion.and_then(|backend| backend.replay_policy());
                Some(
                    decode(method, request).and_then(|args| {
                        crate::sketches::profiles::query(self.files, args, policy)
                    }),
                )
            }
            METHOD_SKETCH_LIST | METHOD_SKETCH_GET => {
                Some(self.sketch_inspection_query(method, request))
            }
            METHOD_MODEL_TREE => Some(crate::model_tree::query(
                self.files,
                &mut self.part_topology,
                request,
            )),
            METHOD_BODY_LIST => Some(crate::part_topology::query(
                self.files,
                &mut self.part_topology,
                method,
                request,
            )),
            METHOD_TRANSACTION_BEGIN => Some(transactions::begin(self.files, request)),
            _ => None,
        }
    }
}
