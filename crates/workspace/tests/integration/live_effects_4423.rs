// SPDX-License-Identifier: GPL-2.0-only
//! Workspace/host live effects and named refusals for #4423.

use crate::{
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn on_host(run: impl FnOnce(&dyn Caller)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    run(&WorkspaceHost::new(&mut ws, &mut guids, "0.172.0"));
}

fn create(host: &dyn Caller, kind: &str, name: &str) -> u64 {
    call(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": kind, "name": name}),
    )["id"]
        .as_u64()
        .unwrap()
}

fn save_as(host: &dyn Caller, id: u64, path: &str) {
    call(
        host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"document": id, "newFullDocumentName": path}),
    );
}

fn reopen(host: &dyn Caller, path: &str) -> u64 {
    call(host, METHOD_DOCUMENTS_CLOSE_ALL, json!({"force": true}));
    call(
        host,
        METHOD_DOCUMENTS_OPEN,
        json!({"fullDocumentName": path}),
    )["id"]
        .as_u64()
        .unwrap()
}

fn property(host: &dyn Caller, name: &str) -> Option<Value> {
    let listed = call(
        host,
        METHOD_DOCUMENTS_LIST_PROPERTIES,
        json!({"document": 0}),
    );
    listed["properties"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .find(|p| p["name"] == name)
}

#[test]
fn an_assembly_property_follows_its_parameter_across_save_and_open() {
    on_host(|host| {
        let asm = create(host, "assembly", "Frame");
        call(
            host,
            METHOD_PARAMETERS_ADD,
            json!({"name": "span", "expression": "120 mm"}),
        );
        call(
            host,
            METHOD_PARAMETERS_UPDATE,
            json!({"name": "span", "exposedAsProperty": true}),
        );
        let first = property(host, "span").expect("exposed assembly parameter");
        assert_eq!(first["fromParameter"], "span");

        save_as(host, asm, "/work/frame.oam");
        reopen(host, "/work/frame.oam");
        let reopened = property(host, "span").expect("restored exposed parameter");
        assert_eq!(reopened, first);

        let set = json!({
            "document": 0,
            "set": reopened["set"],
            "name": "span",
            "value": reopened["value"],
        });
        let refused = call_err(host, METHOD_DOCUMENTS_SET_PROPERTY, set);
        assert!(refused.contains("owned by parameter"), "{refused}");

        call(
            host,
            METHOD_PARAMETERS_SET,
            json!({"name": "span", "expression": "180 mm"}),
        );
        let updated = property(host, "span").unwrap();
        assert!(updated["value"].to_string().contains("180"), "{updated}");

        call(
            host,
            METHOD_PARAMETERS_UPDATE,
            json!({"name": "span", "exposedAsProperty": false}),
        );
        assert_eq!(property(host, "span"), None);
        call(host, METHOD_DOCUMENTS_SAVE, json!({"document": 0}));
        reopen(host, "/work/frame.oam");
        assert_eq!(property(host, "span"), None);
    });
}
