// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for Wave 3A wired API methods:
//! `sheetMetal.*` (5), `flatPattern.*` (16), `pointClouds.*` (17), `freeform.*` (3),
//! `threads.*` (2), `import.*` (3), `export.*` (1), and `interference.*` (1).

use oblikovati_api::{types::*, wire::*};
use oblikovati_automation::file_host_methods;
use oblikovati_model::{
    history::DocumentSnapshot,
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::path::Path;

#[path = "wave3a_apis/pointclouds_and_more.rs"]
mod pointclouds_and_more;

#[derive(Default)]
pub(crate) struct SilentObserver;
impl TransactionObserver for SilentObserver {
    fn before(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}
impl WorkspaceObserver for SilentObserver {
    fn interest_client_present(&self, _: &str) -> bool {
        false
    }
    fn unavailable_interest_clients(&mut self, _: u64, _: &str, _: &[String]) {}
    fn created(&mut self, _: u64, _: IdentityRegistration) {}
    fn opened(&mut self, _: u64, _: IdentityRegistration) {}
    fn activated(&mut self, _: u64) {}
    fn closed(&mut self, _: u64, _: Option<u64>) {}
    fn saved(&mut self, _: u64) {}
    fn path_changed(&mut self, _: u64, _: &Path, _: &Path) {}
    fn before_open(&mut self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn before_save(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn before_close(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
}

pub(crate) struct SequenceGuids(u64);
impl GuidSource for SequenceGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .expect("guid"))
    }
}

pub(crate) fn workspace_with_doc(
    kind: DocumentType,
    name: &str,
    sub_type: Option<&str>,
) -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    SequenceGuids,
    u64,
) {
    let mut guids = SequenceGuids(0);
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut pkg = DocumentPackage::empty(kind, name);
    if let Some(st) = sub_type {
        pkg = pkg.with_sub_type(st);
    }
    let path = format!("/{name}.obk");
    let doc_id = files
        .create(Path::new(&path), pkg, SilentObserver, "test", &mut guids)
        .expect("create doc")
        .session_id;
    (files, guids, doc_id)
}

#[test]
fn inventory_contains_all_48_wave3a_methods() {
    let methods = file_host_methods();
    let expected = [
        METHOD_SHEET_METAL_BEND_ALLOWANCE,
        METHOD_SHEET_METAL_BENDS,
        METHOD_SHEET_METAL_GET_STYLE,
        METHOD_SHEET_METAL_SET_STYLE,
        METHOD_SHEET_METAL_UNFOLD,
        METHOD_FLAT_PATTERN_ACTIVATE_ORIENTATION,
        METHOD_FLAT_PATTERN_ADD_CENTERLINE,
        METHOD_FLAT_PATTERN_ADD_ORIENTATION,
        METHOD_FLAT_PATTERN_DELETE_CENTERLINE,
        METHOD_FLAT_PATTERN_DELETE_ORIENTATION,
        METHOD_FLAT_PATTERN_EDGES_OF_TYPE,
        METHOD_FLAT_PATTERN_FACES,
        METHOD_FLAT_PATTERN_GET_SETTINGS,
        METHOD_FLAT_PATTERN_LIST_BEND_ORDER,
        METHOD_FLAT_PATTERN_LIST_CENTERLINES,
        METHOD_FLAT_PATTERN_LIST_ORIENTATIONS,
        METHOD_FLAT_PATTERN_LIST_PLATES,
        METHOD_FLAT_PATTERN_LIST_PUNCHES,
        METHOD_FLAT_PATTERN_MAP_ENTITY,
        METHOD_FLAT_PATTERN_SET_BEND_ORDER,
        METHOD_FLAT_PATTERN_SET_SETTINGS,
        METHOD_POINT_CLOUDS_ADD_CROP,
        METHOD_POINT_CLOUDS_ATTACH,
        METHOD_POINT_CLOUDS_DELETE,
        METHOD_POINT_CLOUDS_DELETE_CROP,
        METHOD_POINT_CLOUDS_FIT_PLANE,
        METHOD_POINT_CLOUDS_FROM_MODEL_SPACE,
        METHOD_POINT_CLOUDS_GET,
        METHOD_POINT_CLOUDS_LIST,
        METHOD_POINT_CLOUDS_LIST_CROPS,
        METHOD_POINT_CLOUDS_NEAREST_POINT,
        METHOD_POINT_CLOUDS_SET_CROP_ACTIVE,
        METHOD_POINT_CLOUDS_SET_DENSITY,
        METHOD_POINT_CLOUDS_SET_DISPLAY_MODE,
        METHOD_POINT_CLOUDS_SET_SCALE,
        METHOD_POINT_CLOUDS_SET_TRANSFORM,
        METHOD_POINT_CLOUDS_SET_VISIBLE,
        METHOD_POINT_CLOUDS_TO_MODEL_SPACE,
        METHOD_FREEFORM_CREASE_EDGES,
        METHOD_FREEFORM_MOVE_VERTICES,
        METHOD_FREEFORM_SET_LEVEL,
        METHOD_THREADS_RESOLVE,
        METHOD_THREADS_TABLE_QUERY,
        METHOD_IMPORT_DWG,
        METHOD_IMPORT_DXF,
        METHOD_IMPORT_PDF,
        METHOD_EXPORT_DXF,
        METHOD_INTERFERENCE_ANALYZE,
    ];
    assert_eq!(expected.len(), 48);
    for method in expected {
        assert!(
            methods.iter().any(|name| name == method),
            "missing Wave 3A method {method}"
        );
    }
}
