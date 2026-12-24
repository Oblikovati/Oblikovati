// SPDX-License-Identifier: GPL-2.0-only
//! `documents.open` tells that it cannot open a document without its content (#4422).

use crate::{
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_LIST, METHOD_DOCUMENTS_OPEN, METHOD_DOCUMENTS_SAVE_AS,
};
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::json;

#[test]
fn a_deferred_open_is_refused_and_opens_nothing() {
    let mut desktop = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = &WorkspaceHost::new(&mut desktop, &mut guids, "0.171.0");
    let made = call(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "drawing", "name": "Sheet"}),
    );
    let path = "/mem/sheet.odd";
    let save = json!({"document": made["id"], "newFullDocumentName": path});
    call(host, METHOD_DOCUMENTS_SAVE_AS, save);
    let before = call(host, METHOD_DOCUMENTS_LIST, json!({}));
    let deferred = json!({"fullDocumentName": path, "visible": true, "deferContent": true});
    let refusal = call_err(host, METHOD_DOCUMENTS_OPEN, deferred).to_string();
    assert!(refusal.contains("deferContent"), "{refusal}");
    assert_eq!(call(host, METHOD_DOCUMENTS_LIST, json!({})), before);
}
