// SPDX-License-Identifier: GPL-2.0-only
//! A saved assembly opens in the Express mode, because each save keeps its picture (#4433).

use crate::{
    host_caller::call,
    mass_rollup_host::{IDENTITY, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DocumentKind;
use oblikovati_part::PrismMeshOptions;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;
use std::path::Path;

const TOP: &str = "/work/Top.oad";
const COARSE: PrismMeshOptions = PrismMeshOptions {
    chord_error: 0.05,
    angular_error: 0.25,
};

/// Save a block and an assembly with it.
fn save_assembly(host: &WorkspaceHost<'_, MemoryDocumentFiles>) {
    let part = create_block_part(host, "Block", None);
    save(host, part, "/work/Block.opd");
    let top = create_document(host, "assembly", "Top");
    let _ = place(host, part, "Block:1", IDENTITY);
    save(host, top, TOP);
    let listed = call(host, METHOD_DOCUMENTS_LIST, json!({}));
    let rows = listed["documents"].as_array().unwrap();
    let clean = rows.iter().all(|row| row["dirty"] != json!(true));
    assert!(clean, "a picture is no change of the document: {listed}");
    call(host, METHOD_DOCUMENTS_CLOSE_ALL, json!({"force": true}));
}

fn save(host: &WorkspaceHost<'_, MemoryDocumentFiles>, document: u64, path: &str) {
    let args = json!({"document": document, "newFullDocumentName": path});
    call(host, METHOD_DOCUMENTS_SAVE_AS, args);
}

#[test]
fn a_saved_assembly_opens_in_the_express_mode() {
    let (mut ws, mut guids) = (
        Workspace::new(MemoryDocumentFiles::default()),
        SeqGuids::default(),
    );
    ws.set_producer_digest_provider(|| Ok("a".repeat(64)));
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    save_assembly(&host);
    let args = json!({"fullDocumentName": TOP, "express": true});
    let opened = call(&host, METHOD_DOCUMENTS_OPEN, args);
    assert_eq!(opened["express"], json!(true), "{opened}");
    drop(host);
    let id = ws.active_document_id().unwrap();
    let shown = ws.dependencies().assembly_snapshot(id).unwrap();
    // A block has six flat faces with two triangles each.
    let triangles = shown.world_display_triangles(COARSE).unwrap();
    assert_eq!(triangles.len(), 12);
}

#[test]
fn a_picture_that_cannot_be_made_is_a_warning() {
    let (mut ws, mut guids) = (
        Workspace::new(MemoryDocumentFiles::default()),
        SeqGuids::default(),
    );
    ws.set_producer_digest_provider(|| Err("no executable".into()));
    let id = ws.create_document(DocumentKind::Assembly, "Top", "test", &mut guids);
    let warnings = ws.save_document_as(id.unwrap(), Path::new(TOP), "test", &mut guids);
    let warnings = warnings.unwrap();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].code, SAVE_WARNING_ASSEMBLY_CACHE_UNAVAILABLE);
    assert!(warnings[0].detail.contains("no executable"), "{warnings:?}");
}
