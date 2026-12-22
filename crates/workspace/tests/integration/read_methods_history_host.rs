// SPDX-License-Identifier: GPL-2.0-only
//! A read-only wire method adds no undo step and keeps the redo steps (#4308).

use crate::{host_caller::call, mass_rollup_host::create_document, seq_guids::SeqGuids};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_sketch::SketchToolSlice;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

/// The action part of a method name that only reads.
fn reads(method: &str) -> bool {
    let action = method.rsplit('.').next().unwrap_or_default();
    ["list", "get", "health", "history", "state", "status"]
        .iter()
        .any(|verb| action.starts_with(verb))
}

fn supported_methods() -> Vec<String> {
    WorkspaceHost::<MemoryDocumentFiles>::supported_methods()
}

fn history(host: &dyn Caller) -> Value {
    call(host, METHOD_TRANSACTION_HISTORY, json!({}))
}

/// Undo one of two steps, thus the document has an undo step and a redo step.
fn with_history(kind: &str, check: impl FnOnce(&dyn Caller)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    create_document(&host, kind, "Doc");
    for author in ["First", "Second"] {
        let author = json!({"set": "Custom", "name": "Author", "value": {"type": "string", "value": author, "unit": ""}});
        call(&host, METHOD_DOCUMENTS_SET_PROPERTY, author);
    }
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    check(&host);
}

#[test]
fn every_list_and_get_method_keeps_the_history_of_every_document_type() {
    for kind in ["part", "assembly", "drawing", "presentation"] {
        with_history(kind, |host| {
            let before = history(host);
            assert_eq!(
                before["entries"].as_array().map(Vec::len),
                Some(2),
                "{before}"
            );
            for method in supported_methods() {
                if reads(&method) {
                    // A method can refuse empty arguments; it must keep the history then too.
                    let _ = host.call(&method, b"{}");
                    assert_eq!(history(host), before, "{kind}: {method}");
                }
            }
        });
    }
}

#[test]
fn the_sketch_queries_keep_the_history() {
    with_history("part", |host| {
        call(host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
        let before = history(host);
        for method in SketchToolSlice::DOCUMENT_QUERY_METHODS {
            let _ = host.call(method, br#"{"sketchIndex": 0}"#);
            assert_eq!(history(host), before, "{method}");
        }
    });
}
