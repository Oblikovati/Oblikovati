// SPDX-License-Identifier: GPL-2.0-only
//! Wave 3A wire handlers remaining in legacy automation (`freeform.*`, `import.*`, `export.*`,
//! and `interference.*`). `sheetMetal.*`, `flatPattern.*`, `pointClouds.*`, and `threads.*`
//! are owned by `oblikovati_workspace::WorkspaceWireExtensions` (#4308).
mod exchange_api;
mod freeform_api;
mod freeform_cage;
mod freeform_nurbs;
mod interference_api;

pub use exchange_api::{EXPORT_EXCHANGE_METHODS, IMPORT_EXCHANGE_METHODS};
pub use freeform_api::FREEFORM_METHODS;
pub use interference_api::INTERFERENCE_METHODS;

use crate::{PartTopologyAccess, PartUpdateAccess};
use oblikovati_api::Error;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Wave3aState {
    freeform_cages: BTreeMap<(u64, u64), freeform_api::FreeformCageState>,
}

impl Wave3aState {
    pub(crate) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
        part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, Error>> {
        if FREEFORM_METHODS.contains(&method) {
            return Some(freeform_api::dispatch(
                files,
                part_update,
                part_topology,
                &mut self.freeform_cages,
                method,
                request,
            ));
        }
        if IMPORT_EXCHANGE_METHODS.contains(&method) || EXPORT_EXCHANGE_METHODS.contains(&method) {
            return Some(exchange_api::dispatch(files, method, request));
        }
        if INTERFERENCE_METHODS.contains(&method) {
            return Some(interference_api::dispatch(files, method, request));
        }
        None
    }
}
