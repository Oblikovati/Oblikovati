// SPDX-License-Identifier: GPL-2.0-only
//! Wave 3A wire handlers: `sheetMetal.*`, `flatPattern.*`, `pointClouds.*`,
//! `freeform.*`, `threads.*`, `import.*`, `export.*`, and `interference.*`.
mod exchange_api;
mod flat_pattern;
mod freeform_api;
mod freeform_cage;
mod freeform_nurbs;
mod interference_api;
mod point_cloud_math;
mod point_clouds;
mod sheet_metal;
mod threads_api;

pub use exchange_api::{EXPORT_EXCHANGE_METHODS, IMPORT_EXCHANGE_METHODS};
pub use flat_pattern::FLAT_PATTERN_METHODS;
pub use freeform_api::FREEFORM_METHODS;
pub use interference_api::INTERFERENCE_METHODS;
pub use point_clouds::POINT_CLOUD_METHODS;
pub use sheet_metal::SHEET_METAL_METHODS;
pub use threads_api::THREAD_API_METHODS;

use crate::{PartTopologyAccess, PartUpdateAccess};
use oblikovati_api::Error;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Wave3aState {
    sheet_metal: BTreeMap<u64, sheet_metal::SheetMetalDocState>,
    point_clouds: BTreeMap<u64, Vec<point_clouds::PointCloudRecord>>,
    point_cloud_plane_counter: usize,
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
        if SHEET_METAL_METHODS.contains(&method) {
            return Some(sheet_metal::dispatch(
                files,
                &mut self.sheet_metal,
                method,
                request,
            ));
        }
        if FLAT_PATTERN_METHODS.contains(&method) {
            return Some(flat_pattern::dispatch(
                files,
                &mut self.sheet_metal,
                method,
                request,
            ));
        }
        if POINT_CLOUD_METHODS.contains(&method) {
            return Some(point_clouds::dispatch(
                files,
                &mut self.point_clouds,
                &mut self.point_cloud_plane_counter,
                method,
                request,
            ));
        }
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
        if THREAD_API_METHODS.contains(&method) {
            return Some(threads_api::dispatch(method, request));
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
