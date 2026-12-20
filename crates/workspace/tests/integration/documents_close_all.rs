// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for `documents.closeAll` saving dirty bound docs and topological close order.

use oblikovati_api::{client::Caller, wire::METHOD_DOCUMENTS_CLOSE_ALL};
use oblikovati_foundation::{
    DocumentGuid, DocumentId, DocumentKind, GuidSource, IdentityTransitionError,
};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{DomainEvent, Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct SeqGuids(u64);

impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call_wire(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut SeqGuids,
    method: &str,
    args: Value,
) -> Result<Value, String> {
    let host = WorkspaceHost::new(ws, guids, "0.170.0");
    let payload = serde_json::to_vec(&args).unwrap();
    host.call(method, &payload)
        .map(|reply| serde_json::from_slice(&reply).unwrap())
        .map_err(|err| err.to_string())
}

#[test]
fn close_all_force_false_saves_dirty_bound_documents() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let created = call_wire(
        &mut ws,
        &mut guids,
        "documents.create",
        json!({"type": "part", "name": "Bound"}),
    )
    .unwrap();
    let id = created["id"].as_u64().unwrap();
    call_wire(
        &mut ws,
        &mut guids,
        "documents.saveAs",
        json!({"document": id, "newFullDocumentName": "/mem/bound.opd"}),
    )
    .unwrap();
    call_wire(
        &mut ws,
        &mut guids,
        "parameters.add",
        json!({"name": "width", "expression": "42 mm"}),
    )
    .unwrap();
    let res = call_wire(
        &mut ws,
        &mut guids,
        METHOD_DOCUMENTS_CLOSE_ALL,
        json!({"force": false}),
    )
    .unwrap();
    assert_eq!(res["closed"], 1);
    assert!(ws.documents().is_empty());
    call_wire(
        &mut ws,
        &mut guids,
        "documents.open",
        json!({"fullDocumentName": "/mem/bound.opd"}),
    )
    .unwrap();
    let param = call_wire(
        &mut ws,
        &mut guids,
        "parameters.get",
        json!({"name": "width"}),
    )
    .unwrap();
    assert_eq!(param["expression"], "42 mm");
}

#[test]
fn close_all_force_false_rejects_dirty_unbound_document() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    call_wire(
        &mut ws,
        &mut guids,
        "documents.create",
        json!({"type": "part", "name": "Scratch"}),
    )
    .unwrap();
    call_wire(
        &mut ws,
        &mut guids,
        "parameters.add",
        json!({"name": "h", "expression": "10 mm"}),
    )
    .unwrap();
    let err = call_wire(
        &mut ws,
        &mut guids,
        METHOD_DOCUMENTS_CLOSE_ALL,
        json!({"force": false}),
    )
    .unwrap_err();
    assert!(err.contains("no path"), "unexpected error: {err}");
    assert_eq!(ws.documents().len(), 1);
}

#[test]
fn close_all_force_true_discards_dirty_unbound_documents() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    call_wire(
        &mut ws,
        &mut guids,
        "documents.create",
        json!({"type": "part", "name": "DirtyPart"}),
    )
    .unwrap();
    call_wire(
        &mut ws,
        &mut guids,
        "parameters.add",
        json!({"name": "h", "expression": "10 mm"}),
    )
    .unwrap();
    call_wire(
        &mut ws,
        &mut guids,
        "documents.create",
        json!({"type": "assembly", "name": "DirtyAsm"}),
    )
    .unwrap();
    let res = call_wire(
        &mut ws,
        &mut guids,
        METHOD_DOCUMENTS_CLOSE_ALL,
        json!({"force": true}),
    )
    .unwrap();
    assert_eq!(res["closed"], 2);
    assert!(ws.documents().is_empty());
}

fn closed_doc_ids(events: Vec<DomainEvent>) -> Vec<DocumentId> {
    events
        .into_iter()
        .filter_map(|e| match e {
            DomainEvent::DocumentClosed { id, .. } => Some(id),
            _ => None,
        })
        .collect()
}

#[test]
fn close_all_closes_lower_id_parent_before_higher_id_sub_assembly() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let parent = ws
        .create_document(DocumentKind::Assembly, "ParentAsm", "0.170.0", &mut guids)
        .unwrap();
    let child = ws
        .create_document(DocumentKind::Assembly, "SubAsm", "0.170.0", &mut guids)
        .unwrap();
    let part = ws
        .create_document(DocumentKind::Part, "LeafPart", "0.170.0", &mut guids)
        .unwrap();
    assert!(parent.raw() < child.raw() && child.raw() < part.raw());
    ws.link_documents(part, child, "LeafPart.opd").unwrap();
    ws.link_documents(child, parent, "SubAsm.oad").unwrap();
    let mut sub = ws.events().subscribe_from_start();
    let _ = ws.events().drain_for(&mut sub);
    let res = call_wire(
        &mut ws,
        &mut guids,
        METHOD_DOCUMENTS_CLOSE_ALL,
        json!({"force": true}),
    )
    .unwrap();
    assert_eq!(res["closed"], 3);
    assert_eq!(
        closed_doc_ids(ws.events().drain_for(&mut sub)),
        vec![parent, child, part]
    );
}
