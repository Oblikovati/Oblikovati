// SPDX-License-Identifier: GPL-2.0-only
//! Linked parameter tables and Derived Parts follow the open source document (#4424, #4425).

use crate::{
    host_caller::{call, call_err, kept_path},
    mass_rollup_host::{create_block_part, create_document},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn set(host: &dyn Caller, method: &str, name: &str, expression: &str) {
    call(
        host,
        method,
        json!({ "name": name, "expression": expression }),
    );
}

fn activate(host: &dyn Caller, id: u64) {
    call(host, METHOD_DOCUMENTS_ACTIVATE, json!({ "id": id }));
}

fn value(host: &dyn Caller, name: &str) -> Value {
    call(host, METHOD_PARAMETERS_GET, json!({ "name": name }))["value"].clone()
}

fn tables(host: &dyn Caller) -> Value {
    call(host, METHOD_PARAMETERS_DERIVED_TABLES_LIST, json!({}))["tables"].clone()
}

fn link(host: &dyn Caller, source: &str, linked: &[&str]) -> Value {
    let args = json!({ "sourceDocument": source, "linked": linked });
    call(host, METHOD_PARAMETERS_DERIVED_TABLES_ADD, args)
}

/// "Gear" with two parameters, and the active document "Case".
fn gear_and_case(host: &dyn Caller) -> (u64, u64) {
    let gear = create_document(host, "part", "Gear");
    set(host, METHOD_PARAMETERS_ADD, "module", "2 mm");
    set(host, METHOD_PARAMETERS_ADD, "teeth", "20");
    (gear, create_document(host, "part", "Case"))
}

#[test]
fn a_linked_parameter_follows_its_source_through_a_chain_and_an_undo() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let (gear, case) = gear_and_case(&host);
    let table = link(&host, "Gear", &["module"]);
    assert_eq!(table["available"], json!(["module", "teeth"]), "{table}");
    assert_eq!(table["references"][0]["sourceParameter"], "module");
    set(&host, METHOD_PARAMETERS_ADD, "wall", "module * 3");
    assert_eq!(value(&host, "wall"), "6 mm");
    let cover = create_document(&host, "assembly", "Cover");
    link(&host, "Case", &["wall"]);
    activate(&host, gear);
    set(&host, METHOD_PARAMETERS_SET, "module", "5 mm");
    activate(&host, cover);
    assert_eq!(value(&host, "wall"), "15 mm");
    activate(&host, case);
    // The undo gives back a document that is older than the change of the source.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(value(&host, "module"), "5 mm");
}

#[test]
fn the_linked_set_changes_and_the_table_deletes_its_parameters() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let (gear, case) = gear_and_case(&host);
    let id = link(&host, "Gear", &["module"])["id"].clone();
    let teeth = json!({ "id": id, "linked": ["teeth"] });
    let table = call(&host, METHOD_PARAMETERS_DERIVED_TABLES_SET_LINKED, teeth);
    assert_eq!(table["linked"], json!(["teeth"]));
    call_err(&host, METHOD_PARAMETERS_GET, json!({ "name": "module" }));
    activate(&host, gear);
    let detail = call(
        &host,
        METHOD_PARAMETERS_GET_DETAIL,
        json!({ "name": "teeth" }),
    );
    assert_eq!(detail["exposedAsProperty"], true, "{detail}");
    call(&host, METHOD_PARAMETERS_DELETE, json!({ "name": "teeth" }));
    activate(&host, case);
    let health = tables(&host)[0]["health"].to_string();
    assert!(health.contains("no parameter teeth"), "{health}");
    call(
        &host,
        METHOD_PARAMETERS_DERIVED_TABLES_DELETE,
        json!({ "id": id }),
    );
    assert_eq!(tables(&host), Value::Null);
    call_err(&host, METHOD_PARAMETERS_GET, json!({ "name": "teeth" }));
}

#[test]
fn a_source_that_cannot_be_linked_is_refused() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    gear_and_case(&host);
    let add = METHOD_PARAMETERS_DERIVED_TABLES_ADD;
    for source in ["Case", "Shaft"] {
        let error = call_err(&host, add, json!({ "sourceDocument": source }));
        assert!(error.contains("another open document"), "{error}");
    }
    let width = json!({ "sourceDocument": "Gear", "linked": ["width"] });
    let error = call_err(&host, add, width);
    assert!(error.contains("width"), "{error}");
    let unknown = json!({ "id": 7, "linked": [] });
    let error = call_err(&host, METHOD_PARAMETERS_DERIVED_TABLES_SET_LINKED, unknown);
    assert!(error.contains("table 7"), "{error}");
    assert_eq!(tables(&host), Value::Null);
}

fn save_as(host: &dyn Caller, id: u64, path: &str) {
    let args = json!({ "document": id, "newFullDocumentName": path });
    call(host, METHOD_DOCUMENTS_SAVE_AS, args);
}

#[test]
fn a_link_follows_the_first_save_and_reads_the_source_when_the_document_opens() {
    let files = MemoryDocumentFiles::default();
    let mut ws = Workspace::new(files.clone());
    let mut guids = SeqGuids::default();
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
        let (gear, case) = gear_and_case(&host);
        link(&host, "Gear", &["module"]);
        save_as(&host, gear, "/parts/gear.opd");
        assert_eq!(
            tables(&host)[0]["sourceDocument"],
            kept_path("/parts/gear.opd")
        );
        save_as(&host, case, "/parts/case.opd");
        activate(&host, gear);
        set(&host, METHOD_PARAMETERS_SET, "module", "4 mm");
        save_as(&host, gear, "/parts/gear.opd");
    }
    let mut ws = Workspace::new(files);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let open = |path| {
        call(
            &host,
            METHOD_DOCUMENTS_OPEN,
            json!({ "fullDocumentName": path }),
        )
    };
    let case = open("/parts/case.opd")["id"].as_u64().unwrap();
    let health = tables(&host)[0]["health"].to_string();
    assert!(health.contains("is not open"), "{health}");
    assert_eq!(value(&host, "module"), "2 mm");
    open("/parts/gear.opd");
    activate(&host, case);
    assert_eq!(value(&host, "module"), "4 mm");
    assert_eq!(tables(&host)[0].get("health"), None);
}

#[test]
fn a_derived_part_follows_the_edits_of_its_open_source() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let base = create_block_part(&host, "Base", None);
    save_as(&host, base, "/parts/base.opd");
    let derived = create_document(&host, "part", "Derived");
    save_as(&host, derived, "/parts/derived.opd");
    let args = json!({ "kind": "derive", "args": { "sourcePath": "base.opd" } });
    call(&host, METHOD_FEATURES_ADD, args);
    let volume = || {
        let size = call(&host, METHOD_MODEL_PHYSICAL_PROPERTIES, json!({}));
        size["volume"].as_f64().unwrap()
    };
    assert!((volume() - 8.0).abs() < 1e-6);
    activate(&host, base);
    let block = json!({ "kind": "block", "min": [5, 0, 0], "max": [6, 1, 1] });
    let handle = call(&host, METHOD_BREP_CREATE_PRIMITIVE, block)["handle"].clone();
    let args = json!({ "bodyHandle": handle });
    let second = json!({ "kind": "nonParametricBaseFeature", "args": args });
    call(&host, METHOD_FEATURES_ADD, second);
    activate(&host, derived);
    assert!((volume() - 9.0).abs() < 1e-6, "{}", volume());
}
