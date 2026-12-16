// SPDX-License-Identifier: GPL-2.0-only
//! Real black-box wire RPC, AccessKit, and native OS input helpers for document & file steps.

use crate::{KEYSYM_CONTROL_L, a11y::collect_accessible_text, world::BddWorld};
use oblikovati_api::wire::{
    CloseDocumentArgs, CreateDocumentArgs, DocumentInfo, ExecuteCommandArgs, ListPropertiesArgs,
    OpenDocumentArgs, SaveDocumentArgs,
};
use std::path::PathBuf;

pub(super) fn ensure_app_running(world: &mut BddWorld) {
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

pub(super) fn create_document(world: &mut BddWorld, doc_type: &str, name: &str) -> u64 {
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

pub(super) fn ensure_open_document(world: &mut BddWorld, doc_type: &str, name: &str) -> u64 {
    ensure_app_running(world);
    let docs = list_documents(world);
    if let Some(doc) = docs.iter().find(|d| d.active).or_else(|| docs.first()) {
        record_active_doc(world, doc);
        return doc.id;
    }
    create_document(world, doc_type, name)
}

pub(super) fn open_fixture(world: &mut BddWorld, relative: &str) -> u64 {
    ensure_app_running(world);
    let staged = world
        .copy_pinned_fixture(relative)
        .expect("copy pinned fixture");
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: staged.to_string_lossy().into_owned(),
            visible: true,
            ..Default::default()
        })
        .expect("documents.open should succeed");
    record_active_doc(world, &info);
    info.id
}

pub(super) fn stage_fixture_copy(world: &mut BddWorld, relative: &str, alias: &str) -> PathBuf {
    let staged = world
        .copy_pinned_fixture(relative)
        .expect("copy pinned fixture");
    let target = staged.parent().expect("staged fixture parent").join(alias);
    std::fs::copy(&staged, &target).expect("copy staged fixture to alias");
    target
}

pub(super) fn list_documents(world: &BddWorld) -> Vec<DocumentInfo> {
    world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default()
}

pub(super) fn active_document_id(world: &BddWorld) -> u64 {
    let docs = list_documents(world);
    docs.iter()
        .find(|d| d.active)
        .or_else(|| docs.first())
        .map(|d| d.id)
        .or(world.shell.active_document_id)
        .expect("expected an active document")
}

pub(super) fn save_active_document(world: &mut BddWorld) {
    let document = active_document_id(world);
    world
        .client()
        .expect("wire client")
        .documents()
        .save(&SaveDocumentArgs { document })
        .expect("documents.save should succeed");
}

pub(super) fn close_active_document(world: &mut BddWorld, force: bool) {
    let id = active_document_id(world);
    world
        .client()
        .expect("wire client")
        .documents()
        .close(&CloseDocumentArgs { id, force })
        .expect("documents.close should succeed");
}

pub(super) fn click_control(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|err| panic!("click control {label:?}: {err}"));
}

pub(super) fn right_click_control(world: &mut BddWorld, label: &str) {
    world
        .right_click_widget(label)
        .unwrap_or_else(|err| panic!("right-click control {label:?}: {err}"));
}

pub(super) fn double_click_control(world: &mut BddWorld, label: &str) {
    world
        .double_click_widget(label)
        .unwrap_or_else(|err| panic!("double-click control {label:?}: {err}"));
}

pub(super) fn tap_key(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|err| panic!("tap key {key:?}: {err}"));
}

pub(super) fn press_ctrl(world: &mut BddWorld, key: char) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], key as u32)
        .unwrap_or_else(|err| panic!("press Ctrl+{key}: {err}"));
}

pub(super) fn execute_command(world: &mut BddWorld, id: &str) {
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs { id: id.to_owned() })
        .unwrap_or_else(|err| panic!("commands.execute({id:?}): {err}"));
}

pub(super) fn assert_ui_contains_any(world: &BddWorld, terms: &[&str], context: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let text = collect_accessible_text(&nodes).to_lowercase();
    let matched = terms.iter().any(|term| text.contains(&term.to_lowercase()));
    assert!(
        matched,
        "{context}: expected one of {terms:?} in accessible UI tree, got {text:?}"
    );
}

pub(super) fn assert_ui_absent(world: &BddWorld, term: &str, context: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let text = collect_accessible_text(&nodes).to_lowercase();
    assert!(
        !text.contains(&term.to_lowercase()),
        "{context}: expected {term:?} to be absent from accessible UI tree"
    );
}

pub(super) fn assert_doc_count_at_least(world: &BddWorld, min: usize, context: &str) {
    let docs = list_documents(world);
    assert!(
        docs.len() >= min,
        "{context}: expected at least {min} open document(s), got {}",
        docs.len()
    );
}

pub(super) fn assert_active_doc_type(world: &BddWorld, expected: &str, context: &str) {
    let docs = list_documents(world);
    let active = docs
        .iter()
        .find(|d| d.active)
        .or_else(|| docs.first())
        .unwrap_or_else(|| panic!("{context}: expected an active document"));
    assert!(
        active.type_.eq_ignore_ascii_case(expected),
        "{context}: expected active document type {expected:?}, got {:?}",
        active.type_
    );
}

pub(super) fn assert_doc_properties_readable(world: &BddWorld) {
    let document = active_document_id(world);
    let res = world
        .client()
        .expect("wire client")
        .documents()
        .list_properties(&ListPropertiesArgs { document })
        .expect("documents.listProperties should succeed");
    assert!(
        res.properties.is_some(),
        "expected document properties list"
    );
}

pub(super) fn assert_tabs_present(world: &BddWorld, min: usize, context: &str) {
    let tabs = world
        .client()
        .expect("wire client")
        .windows()
        .tabs()
        .expect("windows.tabs should succeed")
        .tabs
        .unwrap_or_default();
    assert!(
        tabs.len() >= min,
        "{context}: expected at least {min} tab(s), got {}",
        tabs.len()
    );
}

fn record_active_doc(world: &mut BddWorld, info: &DocumentInfo) {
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
