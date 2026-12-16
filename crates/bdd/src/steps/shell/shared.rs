// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC, AccessKit, and native OS input helpers deduplicated across
//! all `steps/shell/*_group/` modules (#4307).

use crate::{
    a11y::collect_accessible_text,
    steps::shell::live_shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use cucumber::gherkin::Step;
use oblikovati_api::wire::{CreateDocumentArgs, DocumentInfo, OpenDocumentArgs};

pub(crate) fn ensure_app_running(world: &mut BddWorld) {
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

pub(crate) fn list_documents(world: &BddWorld) -> Vec<DocumentInfo> {
    world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list should succeed")
        .documents
        .unwrap_or_default()
}

pub(crate) fn record_active_doc(world: &mut BddWorld, info: &DocumentInfo) {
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

pub(crate) fn create_document(world: &mut BddWorld, doc_type: &str, name: &str) -> u64 {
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

pub(crate) fn ensure_open_document(world: &mut BddWorld, doc_type: &str, name: &str) -> u64 {
    ensure_app_running(world);
    let docs = list_documents(world);
    if let Some(doc) = docs.iter().find(|d| d.active).or_else(|| docs.first()) {
        record_active_doc(world, doc);
        return doc.id;
    }
    create_document(world, doc_type, name)
}

pub(crate) fn ensure_live_part(world: &mut BddWorld) {
    let _ = ensure_open_document(world, "part", "Part1");
}

pub(crate) fn open_fixture_doc(world: &mut BddWorld, relative: &str) -> u64 {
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

pub(crate) fn open_fixture_live(world: &mut BddWorld, relative: &str) {
    if relative.ends_with(".opd") || relative.ends_with(".oad") || relative.ends_with(".odd") {
        open_pinned_in_live_window(world, relative);
        return;
    }
    let path = world
        .pinned_fixture(relative)
        .expect("resolve pinned fixture");
    assert!(path.exists(), "pinned fixture {relative} must exist");
    ensure_live_part(world);
}

pub(crate) fn click_control(world: &mut BddWorld, label: &str) {
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click widget {label:?}: {e}"));
}

pub(crate) fn right_click_control(world: &mut BddWorld, label: &str) {
    world
        .right_click_widget(label)
        .unwrap_or_else(|e| panic!("right-click widget {label:?}: {e}"));
}

pub(crate) fn double_click_control(world: &mut BddWorld, label: &str) {
    world
        .double_click_widget(label)
        .unwrap_or_else(|e| panic!("double-click widget {label:?}: {e}"));
}

pub(crate) fn tap_key(world: &mut BddWorld, key: &str) {
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap key {key:?}: {e}"));
}

pub(crate) fn tap_live_key(world: &mut BddWorld, key: &str) {
    tap_key(world, key);
}

pub(crate) fn type_live_text(world: &mut BddWorld, text: &str) {
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type text {text:?}: {e}"));
}

pub(crate) fn assert_ui_contains_any(world: &BddWorld, terms: &[&str], context: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let text = collect_accessible_text(&nodes).to_lowercase();
    let matched = terms.iter().any(|term| text.contains(&term.to_lowercase()));
    assert!(
        matched,
        "{context}: expected one of {terms:?} in accessible UI tree, got {text:?}"
    );
}

pub(crate) fn assert_ui_absent(world: &BddWorld, term: &str, context: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let text = collect_accessible_text(&nodes).to_lowercase();
    assert!(
        !text.contains(&term.to_lowercase()),
        "{context}: expected {term:?} to be absent from accessible UI tree"
    );
}

pub(crate) fn assert_a11y_active(world: &BddWorld) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    assert!(!nodes.is_empty(), "expected live accessible UI tree");
}

pub(crate) fn assert_a11y_contains(world: &BddWorld, needle: &str) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        text.to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "expected accessible UI to contain {needle:?}, got {text:?}"
    );
}

pub(crate) fn assert_a11y_absent(world: &BddWorld, needle: &str) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes);
    assert!(
        !text
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "expected accessible UI to omit {needle:?}, got {text:?}"
    );
}

pub(crate) fn assert_ribbon_populated(world: &BddWorld) {
    let ribbon = world
        .client()
        .expect("wire client")
        .ribbon()
        .list()
        .expect("ribbon.list should succeed");
    assert!(
        !ribbon.tabs.unwrap_or_default().is_empty(),
        "expected active ribbon to expose at least one tab"
    );
}

pub(crate) fn assert_status_readable(world: &BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.getText should succeed");
    assert!(
        !status.text.trim().is_empty(),
        "expected non-empty status bar text"
    );
}

pub(crate) fn assert_camera_valid(world: &BddWorld) {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera should succeed");
    assert!(
        cam.eye.x.is_finite() && cam.eye.y.is_finite() && cam.eye.z.is_finite(),
        "expected finite camera eye coordinates"
    );
}

pub(crate) fn assert_table_in_a11y(world: &BddWorld, step: &Step) {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let text = collect_accessible_text(&nodes).to_ascii_lowercase();
    assert!(!nodes.is_empty(), "expected live accessible UI tree");
    let Some(table) = &step.table else {
        return;
    };
    for row in table.rows.iter().skip(1) {
        let Some(first) = row.first().map(|s| s.trim()).filter(|s| !s.is_empty()) else {
            continue;
        };
        assert!(
            text.contains(&first.to_ascii_lowercase()),
            "expected table item {first:?} in accessible UI"
        );
    }
}

pub(crate) fn capture_viewport_frame(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}
