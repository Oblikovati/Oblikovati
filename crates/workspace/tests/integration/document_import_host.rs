// SPDX-License-Identifier: GPL-2.0-only
//! `documents.import` adds the bodies of a STEP or STL file to the active part.

use crate::{
    host_caller::{call, call_err},
    mass_rollup_host::{create_block_part, create_document},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_storage::{MemoryDocumentFiles, NativeDocumentFiles};
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

/// A new path at each call, because the tests run at the same time and delete their files.
pub(crate) fn scratch_file(name: &str) -> PathBuf {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let process = std::process::id();
    std::env::temp_dir().join(format!("oblikovati_import_{process}_{call}_{name}"))
}

/// Write a 2 x 2 x 2 cm block to `path`.
pub(crate) fn export_block(path: &std::path::Path, format: &str) {
    let mut ws = Workspace::new(NativeDocumentFiles);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    create_block_part(&host, "Block", None);
    let args = json!({"path": path, "format": format});
    call(&host, METHOD_DOCUMENTS_EXPORT, args);
}

#[test]
fn imported_block_keeps_its_volume_and_undo_removes_it() {
    for format in ["step", "stl"] {
        let path = scratch_file(&format!("block.{format}"));
        export_block(&path, format);
        let mut ws = Workspace::new(NativeDocumentFiles);
        let mut guids = SeqGuids::default();
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
        create_document(&host, "part", "Target");
        let args = json!({"path": path, "format": format});
        let reply = call(&host, METHOD_DOCUMENTS_IMPORT, args);
        std::fs::remove_file(&path).unwrap();
        assert_eq!(reply["bodyCount"], 1, "{format}: {reply}");
        let size = call(&host, METHOD_MODEL_PHYSICAL_PROPERTIES, json!({}));
        let volume = size["volume"].as_f64().unwrap();
        assert_eq!(reply["solid"], true, "{format}: {reply}");
        assert!((volume - 8.0).abs() < 1e-6, "{format}: {size}");
        call(&host, METHOD_TRANSACTION_UNDO, json!({}));
        let bodies = call(&host, METHOD_BODY_LIST, json!({}))["bodies"].clone();
        assert_eq!(bodies.as_array().map_or(0, Vec::len), 0, "{format}");
    }
}

#[test]
fn the_file_comes_from_the_files_of_the_workspace() {
    let path = scratch_file("in-memory.step");
    export_block(&path, "step");
    let mut files = MemoryDocumentFiles::default();
    files.insert(&path, std::fs::read(&path).unwrap()).unwrap();
    std::fs::remove_file(&path).unwrap();
    let mut ws = Workspace::new(files);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    create_document(&host, "part", "Target");
    let args = json!({"path": path, "format": "step"});
    let reply = call(&host, METHOD_DOCUMENTS_IMPORT, args);
    assert_eq!(reply["bodyCount"], 1, "{reply}");
}

#[test]
fn a_refused_import_leaves_the_part_without_a_new_feature() {
    let mut ws = Workspace::new(NativeDocumentFiles);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    create_document(&host, "part", "Target");
    let path = scratch_file("broken.step");
    std::fs::write(&path, b"ISO-10303-21;").unwrap();
    let args = json!({"path": path, "format": "step"});
    let error = call_err(&host, METHOD_DOCUMENTS_IMPORT, args);
    assert!(error.contains("STEP read"), "{error}");
    let format = json!({"path": path, "format": "dwg"});
    let error = call_err(&host, METHOD_DOCUMENTS_IMPORT, format);
    std::fs::remove_file(&path).unwrap();
    assert!(error.contains("dwg"), "{error}");
    let missing = json!({"path": "/no/such.step", "format": "step"});
    let error = call_err(&host, METHOD_DOCUMENTS_IMPORT, missing);
    assert!(error.contains("/no/such.step"), "{error}");
    let tree = call(&host, METHOD_MODEL_TREE, json!({}));
    let features = tree["features"].as_array().map_or(0, Vec::len);
    assert_eq!(features, 0, "{tree}");
}
