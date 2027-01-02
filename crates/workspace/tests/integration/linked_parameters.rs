// SPDX-License-Identifier: GPL-2.0-only
//! `parameters.derivedTables.*`: a document follows the parameters of another open document (#4391).

use crate::{
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::{Value, json};

type Files = Workspace<MemoryDocumentFiles>;

fn on_host<T>(ws: &mut Files, run: impl FnOnce(&dyn Caller) -> T) -> T {
    let mut guids = SeqGuids::default();
    run(&WorkspaceHost::new(ws, &mut guids, "0.171.0"))
}

fn activate(host: &dyn Caller, id: u64) {
    call(host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": id}));
}

fn value(host: &dyn Caller, name: &str) -> f64 {
    let shown = call(host, METHOD_PARAMETERS_GET_DETAIL, json!({"name": name}));
    shown["modelValue"].as_f64().unwrap()
}

/// Two parts: `Gear` with the parameters width and teeth, and `Case`, which is active.
fn gear_and_case(host: &dyn Caller) -> (u64, u64) {
    let part = |name: &str| {
        let made = call(
            host,
            METHOD_DOCUMENTS_CREATE,
            json!({"type": "part", "name": name}),
        );
        made["id"].as_u64().unwrap()
    };
    let gear = part("Gear");
    for (name, expression) in [("width", "2 cm"), ("teeth", "24")] {
        let args = json!({"name": name, "expression": expression});
        call(host, METHOD_PARAMETERS_ADD, args);
    }
    (gear, part("Case"))
}

fn link(host: &dyn Caller, source: &str, names: &[&str]) -> Value {
    let args = json!({"sourceDocument": source, "linked": names});
    call(host, METHOD_PARAMETERS_DERIVED_TABLES_ADD, args)
}

#[test]
fn a_linked_parameter_follows_each_change_of_its_source() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    on_host(&mut ws, |host| {
        let (gear, case) = gear_and_case(host);
        let table = link(host, "Gear", &["width"]);
        assert_eq!(table["available"], json!(["width", "teeth"]));
        assert_eq!(table["references"][0]["sourceParameter"], "width");
        assert_eq!(table["health"], Value::Null);
        let twice = json!({"name": "twice", "expression": "width * 2"});
        call(host, METHOD_PARAMETERS_ADD, twice);

        activate(host, gear);
        let wider = json!({"name": "width", "expression": "5 cm"});
        call(host, METHOD_PARAMETERS_SET, wider);
        activate(host, case);
        assert_eq!(value(host, "twice"), 10.0);

        activate(host, gear);
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        activate(host, case);
        assert_eq!(value(host, "twice"), 4.0);
        // The change came from the other document, thus the first step to undo here is the
        // parameter, and not a value of the source.
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        assert_eq!(value(host, "width"), 2.0);
    });
}

#[test]
fn an_undo_of_the_reader_does_not_bring_an_old_source_value_back() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    on_host(&mut ws, |host| {
        let (gear, case) = gear_and_case(host);
        link(host, "Gear", &["width"]);
        let other = json!({"name": "other", "expression": "1"});
        call(host, METHOD_PARAMETERS_ADD, other);
        activate(host, gear);
        let wider = json!({"name": "width", "expression": "5 cm"});
        call(host, METHOD_PARAMETERS_SET, wider);
        activate(host, case);
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        assert_eq!(value(host, "width"), 5.0);
    });
}

#[test]
fn links_change_and_go_and_a_closed_source_is_named() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    on_host(&mut ws, |host| {
        let (gear, _) = gear_and_case(host);
        let id = link(host, "Gear", &["width"])["id"].clone();
        let args = json!({"id": id, "linked": ["teeth"]});
        let table = call(host, METHOD_PARAMETERS_DERIVED_TABLES_SET_LINKED, args);
        assert_eq!(table["linked"], json!(["teeth"]));
        assert_eq!(value(host, "teeth"), 24.0);
        call_err(host, METHOD_PARAMETERS_GET, json!({"name": "width"}));

        call(
            host,
            METHOD_DOCUMENTS_CLOSE,
            json!({"id": gear, "force": true}),
        );
        let listed = call(host, METHOD_PARAMETERS_DERIVED_TABLES_LIST, json!({}));
        let health = listed["tables"][0]["health"].as_str().unwrap();
        assert!(health.contains("Gear is not open"), "{health}");
        assert_eq!(value(host, "teeth"), 24.0);

        call(
            host,
            METHOD_PARAMETERS_DERIVED_TABLES_DELETE,
            json!({"id": id}),
        );
        call_err(host, METHOD_PARAMETERS_GET, json!({"name": "teeth"}));
    });
}

#[test]
fn a_bad_source_is_refused_with_its_name() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    on_host(&mut ws, |host| {
        let (gear, _) = gear_and_case(host);
        let add = |source: &str, names: &[&str]| {
            let args = json!({"sourceDocument": source, "linked": names});
            call_err(host, METHOD_PARAMETERS_DERIVED_TABLES_ADD, args)
        };
        assert!(add("Missing", &[]).contains("\"Missing\""));
        assert!(add("Case", &[]).contains("another open document"));
        assert!(add("Gear", &["depth"]).contains("depth"));
        let list = call(host, METHOD_PARAMETERS_DERIVED_TABLES_LIST, json!({}));
        assert_eq!(list["tables"], Value::Null);

        link(host, "Gear", &["width"]);
        activate(host, gear);
        assert!(add("Case", &[]).contains("does not read"));
    });
}

#[test]
fn all_model_values_go_to_one_end_of_their_tolerance() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    on_host(&mut ws, |host| {
        let (gear, _) = gear_and_case(host);
        activate(host, gear);
        let tolerance = json!({"name": "width", "mode": "symmetric", "upper": "1 mm"});
        call(host, METHOD_PARAMETERS_SET_TOLERANCE, tolerance);
        let upper = json!({"modelValueType": "upper"});
        let moved = call(host, METHOD_PARAMETERS_SET_ALL_MODEL_VALUE_TYPE, upper);
        assert_eq!(moved["affected"], 1);
        assert!((value(host, "width") - 2.1).abs() <= 2.1 * f64::EPSILON);
    });
}

#[test]
fn a_closed_file_gives_its_parameters_and_gets_no_tab() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let case = on_host(&mut ws, |host| {
        let (gear, case) = gear_and_case(host);
        activate(host, gear);
        let file = json!({"newFullDocumentName": "/gear.opd"});
        call(host, METHOD_DOCUMENTS_SAVE_AS, file);
        call(
            host,
            METHOD_DOCUMENTS_CLOSE,
            json!({"id": gear, "force": true}),
        );
        activate(host, case);
        case
    });
    let mut guids = SeqGuids::default();
    let file = std::path::Path::new("/gear.opd");
    let source = ws.open_link_source(file, "0.171.0", &mut guids).unwrap();
    assert!(ws.is_background_document(source));
    assert_eq!(ws.active_document_id().unwrap().raw(), case);
    let again = ws.open_link_source(file, "0.171.0", &mut guids).unwrap();
    assert_eq!(again, source);
    let name = ws.parameter_link_sources()[0].reference.clone();
    on_host(&mut ws, |host| {
        link(host, &name, &["width"]);
        assert_eq!(value(host, "width"), 2.0);
    });
}

#[test]
fn a_file_without_parameters_is_refused_and_does_not_stay_open() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    on_host(&mut ws, |host| {
        let plain = call(
            host,
            METHOD_DOCUMENTS_CREATE,
            json!({"type": "part", "name": "Plain"}),
        );
        let file = json!({"newFullDocumentName": "/plain.opd"});
        call(host, METHOD_DOCUMENTS_SAVE_AS, file);
        let closed = json!({"id": plain["id"], "force": true});
        call(host, METHOD_DOCUMENTS_CLOSE, closed);
        call(
            host,
            METHOD_DOCUMENTS_CREATE,
            json!({"type": "part", "name": "Case"}),
        );
    });
    let mut guids = SeqGuids::default();
    let file = std::path::Path::new("/plain.opd");
    let refused = ws
        .open_link_source(file, "0.171.0", &mut guids)
        .unwrap_err();
    assert!(
        refused.to_string().contains("no parameters to link"),
        "{refused}"
    );
    assert_eq!(ws.documents().len(), 1);
}
