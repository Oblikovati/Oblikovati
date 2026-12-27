// SPDX-License-Identifier: GPL-2.0-only
//! A Derived Part reads its source from the workspace files (#4308).

use crate::{
    host_caller::{call, call_err},
    mass_rollup_host::{create_block_part, create_document},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

const BASE: &str = "/parts/base.opd";
const DERIVED: &str = "/parts/derived.opd";

fn volume(host: &dyn Caller) -> f64 {
    let size = call(host, METHOD_MODEL_PHYSICAL_PROPERTIES, json!({}));
    size["volume"].as_f64().unwrap()
}

fn save_as(host: &dyn Caller, id: u64, path: &str) {
    call(
        host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "document": id, "newFullDocumentName": path }),
    );
}

fn derive(args: Value) -> Value {
    json!({ "kind": "derive", "args": args })
}

/// Save the source, and a part that derives it with twice the size; then close both.
fn save_source_and_derived(host: &dyn Caller) {
    let base = create_block_part(host, "Base", None);
    save_as(host, base, BASE);
    let target = create_document(host, "part", "Target");
    // The path is relative to the folder of the part, thus the part needs a path first.
    save_as(host, target, DERIVED);
    let args = json!({ "sourcePath": "base.opd", "scale": 2.0 });
    let reply = call(host, METHOD_FEATURES_ADD, derive(args));
    assert_eq!(reply["healthy"], true, "{reply}");
    assert!((volume(host) - 64.0).abs() < 1e-6);
    call(host, METHOD_TRANSACTION_UNDO, json!({}));
    call(host, METHOD_TRANSACTION_REDO, json!({}));
    assert!((volume(host) - 64.0).abs() < 1e-6);
    save_as(host, target, DERIVED);
}

#[test]
fn a_derived_part_finds_its_source_when_it_opens_again() {
    let files = MemoryDocumentFiles::default();
    let mut ws = Workspace::new(files.clone());
    let mut guids = SeqGuids::default();
    save_source_and_derived(&WorkspaceHost::new(&mut ws, &mut guids, "0.171.0"));
    let mut ws = Workspace::new(files);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": DERIVED }),
    );
    assert!((volume(&host) - 64.0).abs() < 1e-6);
}

#[test]
fn a_part_opens_without_its_source_and_the_feature_says_why() {
    let files = MemoryDocumentFiles::default();
    let mut ws = Workspace::new(files.clone());
    let mut guids = SeqGuids::default();
    save_source_and_derived(&WorkspaceHost::new(&mut ws, &mut guids, "0.171.0"));
    let mut alone = MemoryDocumentFiles::default();
    alone.insert(DERIVED, files.get(DERIVED).unwrap()).unwrap();
    let mut ws = Workspace::new(alone);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": DERIVED }),
    );
    let tree = call(&host, METHOD_MODEL_TREE, json!({})).to_string();
    assert!(tree.contains("was not loaded"), "{tree}");
}

#[test]
fn a_source_that_the_workspace_cannot_use_is_refused() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let target = create_document(&host, "part", "Target");
    save_as(&host, target, DERIVED);
    for (path, reason) in [
        ("/parts/none.opd", "none.opd"),
        (DERIVED, "other than the active"),
    ] {
        let error = call_err(
            &host,
            METHOD_FEATURES_ADD,
            derive(json!({ "sourcePath": path })),
        );
        assert!(error.contains(reason), "{path}: {error}");
    }
    let error = call_err(&host, METHOD_FEATURES_ADD, derive(json!({})));
    assert!(error.contains("sourcePath"), "{error}");
}

#[test]
fn the_derive_panel_loads_its_source_in_one_undo_step() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
        let base = create_block_part(&host, "Base", None);
        save_as(&host, base, BASE);
        let target = create_document(&host, "part", "Target");
        save_as(&host, target, DERIVED);
    }
    for (path, is_made) in [("none.opd", false), ("base.opd", true)] {
        let tool = ws.start_command_in_repl("Create.Derive", ToolLaunchMode::Create);
        tool.unwrap();
        let path = PanelValue::Text(path.into());
        let shown = ws.edit_active_tool_field("source", path);
        assert!(shown.error.is_empty(), "{}", shown.error);
        let made = ws.commit_active_tool(false);
        assert_eq!(made.is_ok(), is_made, "{made:?}");
    }
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    assert!((volume(&host) - 8.0).abs() < 1e-6);
    let tree = call(&host, METHOD_MODEL_TREE, json!({})).to_string();
    assert!(tree.contains("Derive1"), "{tree}");
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    let tree = call(&host, METHOD_MODEL_TREE, json!({})).to_string();
    assert!(!tree.contains("Derive1"), "{tree}");
}
