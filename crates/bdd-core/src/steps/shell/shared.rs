// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC, AccessKit, and native OS input helpers deduplicated across
//! all `steps/shell/*_group/` modules (#4307).

use crate::world::BddWorld;
use oblikovati_api::wire::{CreateDocumentArgs, DocumentInfo};

pub fn ensure_app_running(world: &mut BddWorld) {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati window");
    }
    let version = world
        .client()
        .expect("wire client")
        .application()
        .api_version()
        .expect("application.apiVersion should succeed");
    assert!(
        !version.version.is_empty(),
        "expected non-empty API version"
    );
}

pub fn list_documents(world: &BddWorld) -> Vec<DocumentInfo> {
    world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default()
}

pub fn record_active_doc(world: &mut BddWorld, info: &DocumentInfo) {
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name.clone());
    if !world
        .shell
        .open_documents
        .iter()
        .any(|(_, id)| *id == info.id)
    {
        world
            .shell
            .open_documents
            .push((info.name.clone(), info.id));
    }
}

pub fn create_document(world: &mut BddWorld, doc_type: &str, name: &str) -> u64 {
    ensure_app_running(world);
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .create(&CreateDocumentArgs {
            type_: doc_type.to_owned(),
            name: name.to_owned(),
            ..Default::default()
        })
        .expect("documents.create should succeed");
    record_active_doc(world, &info);
    info.id
}

pub fn ensure_open_document(world: &mut BddWorld, doc_type: &str, name: &str) -> u64 {
    ensure_app_running(world);
    let docs = list_documents(world);
    if let Some(doc) = docs.iter().find(|d| d.active).or_else(|| docs.first()) {
        record_active_doc(world, doc);
        return doc.id;
    }
    create_document(world, doc_type, name)
}

pub fn ensure_live_part(world: &mut BddWorld) {
    let _ = ensure_open_document(world, "part", "Part1");
}

pub fn click_control(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click widget {label:?}: {e}"));
}

pub fn tap_key(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap key {key:?}: {e}"));
}

pub fn tap_live_key(world: &mut BddWorld, key: &str) {
    tap_key(world, key);
}
