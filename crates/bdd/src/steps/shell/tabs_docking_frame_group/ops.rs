// SPDX-License-Identifier: GPL-2.0-only
//! Real black-box wire RPC, AccessKit, and native OS input helpers for tabs, docking, home/recent,
//! QAT, and main window frame steps.

use crate::{a11y::collect_accessible_text, world::BddWorld};
use oblikovati_api::wire::{
    ActivateViewTabArgs, CloseViewTabArgs, CreateDocumentArgs, OpenDocumentArgs,
    SetDockableWindowVisibleArgs, ViewTabInfo,
};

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
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name);
    info.id
}

pub(super) fn ensure_open_document(world: &mut BddWorld, doc_type: &str, name: &str) -> u64 {
    ensure_app_running(world);
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    if let Some(doc) = docs.iter().find(|d| d.active).or_else(|| docs.first()) {
        world.shell.active_document_id = Some(doc.id);
        world.shell.active_document_name = Some(doc.name.clone());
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
    world.shell.active_document_id = Some(info.id);
    world.shell.active_document_name = Some(info.name);
    info.id
}

pub(super) fn list_tabs(world: &BddWorld) -> Vec<ViewTabInfo> {
    world
        .client()
        .expect("wire client")
        .windows()
        .tabs()
        .expect("windows.tabs should succeed")
        .tabs
        .unwrap_or_default()
}

pub(super) fn activate_tab_index(world: &mut BddWorld, index: usize) {
    let tabs = list_tabs(world);
    let target = tabs
        .get(index)
        .or_else(|| tabs.first())
        .expect("expected at least one document tab");
    world
        .client()
        .expect("wire client")
        .windows()
        .activate_tab(&ActivateViewTabArgs {
            document: target.document,
        })
        .expect("windows.activateTab should succeed");
}

pub(super) fn close_active_tab(world: &mut BddWorld, force: bool) {
    let tabs = list_tabs(world);
    let target = tabs
        .iter()
        .find(|t| t.active)
        .or_else(|| tabs.first())
        .expect("expected an active document tab");
    world
        .client()
        .expect("wire client")
        .windows()
        .close_tab(&CloseViewTabArgs {
            document: target.document,
            force,
        })
        .expect("windows.closeTab should succeed");
}

pub(super) fn set_dockable_visible(world: &mut BddWorld, id: &str, visible: bool) {
    world
        .client()
        .expect("wire client")
        .dockable_windows()
        .set_visible(&SetDockableWindowVisibleArgs {
            id: id.to_owned(),
            visible,
        })
        .expect("dockableWindows.setVisible should succeed");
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

pub(super) fn assert_tab_count_at_least(world: &BddWorld, min: usize, context: &str) {
    let tabs = list_tabs(world);
    assert!(
        tabs.len() >= min,
        "{context}: expected at least {min} tab(s), got {}",
        tabs.len()
    );
}

pub(super) fn assert_frame_count_at_least(world: &BddWorld, min: usize, context: &str) {
    let frames = world
        .client()
        .expect("wire client")
        .windows()
        .frames()
        .expect("windows.frames should succeed")
        .frames
        .unwrap_or_default();
    assert!(
        frames.len() >= min,
        "{context}: expected at least {min} view frame(s), got {}",
        frames.len()
    );
}

pub(super) fn assert_dockable_windows_available(world: &BddWorld, context: &str) {
    let res = world
        .client()
        .expect("wire client")
        .dockable_windows()
        .list()
        .expect("dockableWindows.list should succeed");
    assert!(
        res.windows.is_some(),
        "{context}: expected dockable windows list from host"
    );
}

pub(super) fn assert_active_doc_open(world: &BddWorld, context: &str) {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default();
    assert!(
        !docs.is_empty(),
        "{context}: expected at least one open document"
    );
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
