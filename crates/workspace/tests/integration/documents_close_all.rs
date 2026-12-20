// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for `documents.closeAll` saving dirty bound docs and topological close order.

use crate::seq_guids::SeqGuids;
use oblikovati_api::{client::Caller, wire::METHOD_DOCUMENTS_CLOSE_ALL};
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{DomainEvent, Workspace, WorkspaceHost};
use serde_json::{Value, json};

struct CloseAllHarness {
    ws: Workspace<MemoryDocumentFiles>,
    guids: SeqGuids,
}

impl CloseAllHarness {
    fn new() -> Self {
        Self {
            ws: Workspace::new(MemoryDocumentFiles::default()),
            guids: SeqGuids::default(),
        }
    }

    fn call(&mut self, method: &str, args: Value) -> Result<Value, String> {
        let host = WorkspaceHost::new(&mut self.ws, &mut self.guids, "0.170.0");
        let payload = serde_json::to_vec(&args).unwrap();
        host.call(method, &payload)
            .map(|reply| serde_json::from_slice(&reply).unwrap())
            .map_err(|err| err.to_string())
    }

    fn create_dirty_part(&mut self, name: &str, save_as: Option<&str>, param: (&str, &str)) {
        let doc = self
            .call("documents.create", json!({"type": "part", "name": name}))
            .unwrap();
        let id = doc["id"].as_u64().unwrap();
        if let Some(path) = save_as {
            let args = json!({"document": id, "newFullDocumentName": path});
            self.call("documents.saveAs", args).unwrap();
        }
        let args = json!({"name": param.0, "expression": param.1});
        self.call("parameters.add", args).unwrap();
    }

    fn close_all(&mut self, force: bool) -> Result<Value, String> {
        self.call(METHOD_DOCUMENTS_CLOSE_ALL, json!({"force": force}))
    }

    fn setup_hierarchy(&mut self) -> (DocumentId, DocumentId, DocumentId) {
        let parent = self
            .ws
            .create_document(
                DocumentKind::Assembly,
                "ParentAsm",
                "0.170.0",
                &mut self.guids,
            )
            .unwrap();
        let child = self
            .ws
            .create_document(DocumentKind::Assembly, "SubAsm", "0.170.0", &mut self.guids)
            .unwrap();
        let part = self
            .ws
            .create_document(DocumentKind::Part, "LeafPart", "0.170.0", &mut self.guids)
            .unwrap();
        assert!(parent.raw() < child.raw() && child.raw() < part.raw());
        self.ws.link_documents(part, child, "LeafPart.opd").unwrap();
        self.ws.link_documents(child, parent, "SubAsm.oad").unwrap();
        (parent, child, part)
    }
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
fn close_all_force_false_saves_dirty_bound_documents() {
    let mut h = CloseAllHarness::new();
    h.create_dirty_part("Bound", Some("/mem/bound.opd"), ("width", "42 mm"));
    assert_eq!(h.close_all(false).unwrap()["closed"], 1);
    assert!(h.ws.documents().is_empty());
    let open = json!({"fullDocumentName": "/mem/bound.opd"});
    h.call("documents.open", open).unwrap();
    let param = h.call("parameters.get", json!({"name": "width"})).unwrap();
    assert_eq!(param["expression"], "42 mm");
}

#[test]
fn close_all_force_false_rejects_dirty_unbound_document() {
    let mut h = CloseAllHarness::new();
    h.create_dirty_part("Scratch", None, ("h", "10 mm"));
    let err = h.close_all(false).unwrap_err();
    assert!(err.contains("no path"), "unexpected error: {err}");
    assert_eq!(h.ws.documents().len(), 1);
}

#[test]
fn close_all_force_true_discards_dirty_unbound_documents() {
    let mut h = CloseAllHarness::new();
    h.create_dirty_part("DirtyPart", None, ("h", "10 mm"));
    let asm = json!({"type": "assembly", "name": "DirtyAsm"});
    h.call("documents.create", asm).unwrap();
    assert_eq!(h.close_all(true).unwrap()["closed"], 2);
    assert!(h.ws.documents().is_empty());
}

#[test]
fn close_all_closes_lower_id_parent_before_higher_id_sub_assembly() {
    let mut h = CloseAllHarness::new();
    let (parent, child, part) = h.setup_hierarchy();
    let mut sub = h.ws.events().subscribe_from_start();
    let _ = h.ws.events().drain_for(&mut sub);
    assert_eq!(h.close_all(true).unwrap()["closed"], 3);
    let closed = closed_doc_ids(h.ws.events().drain_for(&mut sub));
    assert_eq!(closed, vec![parent, child, part]);
}
