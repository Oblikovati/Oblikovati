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
use std::path::{Path, PathBuf};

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
    open_document_path(world, &staged)
}

fn open_document_path(world: &mut BddWorld, path: &Path) -> u64 {
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path.to_string_lossy().into_owned(),
            visible: true,
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("documents.open({}) failed: {e}", path.display()));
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

/// Start a process whose Recent list holds each document of a pinned fixture directory.
///
/// # Example
/// `open_recent_profile(world, "fixtures/cad/home-recent-native")`
pub(crate) fn open_recent_profile(world: &mut BddWorld, relative_dir: &str) {
    let folder = world
        .copy_pinned_fixture(relative_dir)
        .expect("copy pinned fixture directory");
    world.require_fresh_profile();
    ensure_app_running(world);
    for path in native_documents_in(&folder) {
        open_document_path(world, &path);
    }
}

/// Native documents directly in `folder`, sorted so that the Recent order is repeatable.
fn native_documents_in(folder: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("read fixture directory {}: {e}", folder.display()));
    let mut found: Vec<PathBuf> = entries
        .map(|entry| entry.expect("fixture directory entry").path())
        .filter(|path| is_native_document(path))
        .collect();
    found.sort();
    assert!(
        !found.is_empty(),
        "fixture directory {}: expected .opd, .oad, or .odd documents",
        folder.display()
    );
    found
}

fn is_native_document(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| matches!(ext, "opd" | "oad" | "odd"))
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

/// Press `key` while `modifier` is held, both given by name (`"Alt"`, `"F4"`).
pub(crate) fn press_live_combo(world: &mut BddWorld, modifier: &str, key: &str) {
    let resolve = |name: &str| {
        crate::input_actions::named_key_keysym(name)
            .unwrap_or_else(|e| panic!("key name {name:?} in {modifier}+{key}: {e}"))
    };
    let (held, pressed) = (resolve(modifier), resolve(key));
    world
        .key_combo(&[held], pressed)
        .unwrap_or_else(|e| panic!("press {modifier}+{key}: {e}"));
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

/// Assert the live status bar mentions one of `terms` (case-insensitive).
pub(crate) fn assert_status_contains_any(world: &BddWorld, terms: &[&str], context: &str) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.getText should succeed")
        .text;
    let lower = status.to_ascii_lowercase();
    assert!(
        terms
            .iter()
            .any(|t| lower.contains(&t.to_ascii_lowercase())),
        "{context}: expected status text to mention one of {terms:?}, got {status:?}"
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

pub(crate) fn assert_no_modal_prompt(world: &mut BddWorld, context: &str) {
    let (pid, nodes) = query_live_a11y_nodes(world, context)
        .unwrap_or_else(|| panic!("{context}: application exited unexpectedly"));
    assert_nodes_have_no_modal_prompt(pid, &nodes, context);
}

pub(crate) fn assert_no_modal_prompt_while_closing(world: &mut BddWorld, context: &str) {
    let Some((pid, nodes)) = query_live_a11y_nodes(world, context) else {
        return;
    };
    assert_nodes_have_no_modal_prompt(pid, &nodes, context);
}

fn assert_nodes_have_no_modal_prompt(pid: u32, nodes: &[crate::a11y::A11yNode], context: &str) {
    assert!(
        !nodes.is_empty(),
        "{context}: empty AT-SPI tree while pid {pid} is still running"
    );
    assert!(
        !nodes.iter().any(is_modal_prompt_node),
        "{context}: unexpected modal prompt"
    );
}

fn query_live_a11y_nodes(
    world: &mut BddWorld,
    context: &str,
) -> Option<(u32, Vec<crate::a11y::A11yNode>)> {
    let proc = world
        .process
        .as_mut()
        .unwrap_or_else(|| panic!("{context}: expected a live application process, got none"));
    let pid = proc.pid();
    let exited = proc
        .has_exited()
        .unwrap_or_else(|e| panic!("{context}: poll pid {pid}: {e}"));
    if exited {
        return None;
    }
    let nodes = crate::a11y::query_accessible_widgets(pid)
        .unwrap_or_else(|e| panic!("{context}: AT-SPI query for pid {pid} failed: {e}"));
    (!(nodes.is_empty() && proc.has_exited().unwrap_or(false))).then_some((pid, nodes))
}

fn is_modal_prompt_node(node: &crate::a11y::A11yNode) -> bool {
    let role = node.role.to_ascii_lowercase();
    let name = node.name.to_ascii_lowercase();
    (role.contains("dialog") || role.contains("alert"))
        && ["save changes", "unsaved", "error", "warning"]
            .iter()
            .any(|k| name.contains(k))
}

pub(crate) fn assert_no_context_menu(world: &BddWorld, context: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let has_menu = nodes
        .iter()
        .any(|n| n.role.to_ascii_lowercase().contains("menu item"));
    assert!(!has_menu, "{context}: expected no open context menu items");
}

pub(crate) fn assert_checkbox_unchecked(world: &BddWorld, label: &str, context: &str) {
    let checked_prefix = format!("[x] {}", label.to_ascii_lowercase());
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let text = collect_accessible_text(&nodes).to_ascii_lowercase();
    assert!(
        !text.contains(&checked_prefix),
        "{context}: expected {label:?} to remain unchecked, got {text:?}"
    );
}

pub(crate) fn assert_no_duplicate_tabs(world: &BddWorld, context: &str) {
    let tabs = world
        .client()
        .expect("wire client")
        .windows()
        .tabs()
        .expect("windows.tabs")
        .tabs
        .unwrap_or_default();
    let mut ids = std::collections::BTreeSet::new();
    for tab in &tabs {
        assert!(
            ids.insert(tab.document),
            "{context}: duplicate tab for document {} ({:?})",
            tab.document,
            tab.title
        );
    }
}

pub(crate) fn assert_zero_open_documents(world: &BddWorld, context: &str) {
    let docs = list_documents(world);
    assert!(
        docs.is_empty(),
        "{context}: expected 0 open documents, got {}",
        docs.len()
    );
}

pub(crate) fn assert_part_has_zero_bodies(world: &BddWorld, context: &str) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&oblikovati_api::json::EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(
        bodies.is_empty(),
        "{context}: expected 0 solid bodies, got {}",
        bodies.len()
    );
}

pub(crate) fn assert_assembly_has_zero_occurrences(world: &BddWorld, context: &str) {
    let occs = world
        .client()
        .expect("wire client")
        .assembly()
        .occurrences(&oblikovati_api::json::EmptyObject::default())
        .expect("assembly.occurrences")
        .occurrences
        .unwrap_or_default();
    assert!(
        occs.is_empty(),
        "{context}: expected 0 assembly occurrences, got {}",
        occs.len()
    );
}
