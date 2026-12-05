// SPDX-License-Identifier: GPL-2.0-only
//! Coverage & contract tests for `OwnerDispatch`/`QueuedCaller`, `WorkspaceHost` routing,
//! and multi-document package persistence in `oblikovati-workspace`.

use oblikovati_api::{Error as ApiError, client::Caller};
use oblikovati_foundation::DocumentKind;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{
    PollingDispatchWakeup, Workspace, WorkspaceHost, decode_wire_arguments, owner_dispatch,
};
use serde_json::{Value, json};
use std::{path::Path, thread, time::Duration};

struct PanicCaller;
impl Caller for PanicCaller {
    fn call(&self, _method: &str, _request: &[u8]) -> Result<Vec<u8>, ApiError> {
        panic!("boom");
    }
}

#[test]
fn owner_dispatch_enforces_reentry_timeout_close_and_panic_containment() {
    let (mut owner, caller) = owner_dispatch(1, Duration::from_millis(40), PollingDispatchWakeup);
    assert_eq!(owner.in_progress().unwrap(), None);
    assert_eq!(caller.in_progress().unwrap(), None);
    assert!(caller.wake().is_ok());

    // Owner-thread synchronous reentry is refused.
    let reentry = caller.call("documents.list", b"{}");
    assert!(reentry.is_err());

    // Timeout cancels queued request cleanly before execution.
    let caller_timeout = caller.clone();
    let t = thread::spawn(move || caller_timeout.call("documents.list", b"{}"));
    let err = t.join().unwrap().unwrap_err();
    assert!(err.0.contains("timed out"));

    // drain_ready defers non-ready calls and executes ready calls.
    let host = WorkspaceHost::default();
    let caller_ready = caller.clone();
    let t2 = thread::spawn(move || caller_ready.call("documents.list", b"{}"));
    while owner.pending().unwrap() == 0 {
        thread::yield_now();
    }
    assert_eq!(owner.drain_ready(4, &host, |_, _| false).unwrap(), 0);
    assert_eq!(owner.drain_ready(4, &host, |_, _| true).unwrap(), 1);
    assert!(t2.join().unwrap().is_ok());

    // Panic inside host closes admission cleanly and returns an error to worker.
    let caller_panic = caller.clone();
    let t3 = thread::spawn(move || caller_panic.call("bad.op", b"{}"));
    while owner.pending().unwrap() == 0 {
        thread::yield_now();
    }
    assert_eq!(owner.drain(1, &PanicCaller).unwrap(), 1);
    let panic_err = t3.join().unwrap().unwrap_err();
    assert!(panic_err.0.contains("panicked"));

    // Closed queue rejects subsequent worker calls immediately.
    let caller_closed = caller.clone();
    let closed_err = thread::spawn(move || caller_closed.call("documents.list", b"{}"))
        .join()
        .unwrap()
        .unwrap_err();
    assert!(closed_err.0.contains("closed"));
    owner.close();

    // decode_wire_arguments rejects non-object JSON cleanly.
    let bad: Result<Value, _> = decode_wire_arguments("test.m", b"[1,2,3]");
    assert!(bad.is_err());
}

#[test]
fn workspace_host_routes_assembly_drawing_documents_and_package_io() {
    let host = WorkspaceHost::default();
    let call_ok = |method: &str, args: Value| -> Value {
        let bytes = serde_json::to_vec(&args).unwrap();
        let reply = host
            .call(method, &bytes)
            .unwrap_or_else(|e| panic!("{method} failed: {e}"));
        serde_json::from_slice(&reply).unwrap()
    };

    let p = call_ok("documents.new", json!({ "kind": "part", "name": "P" }));
    let pid = p["id"].as_u64().unwrap();
    call_ok(
        "features.add",
        json!({ "kind": "extrude", "distance_cm": 2.0 }),
    );

    let a = call_ok("documents.new", json!({ "kind": "assembly", "name": "A" }));
    let aid = a["id"].as_u64().unwrap();
    call_ok(
        "assembly.place",
        json!({ "component_doc_id": pid, "component_path": "P.opd" }),
    );
    let ae = call_ok("assembly.evaluate", json!({}));
    assert_eq!(ae["healthy"].as_bool(), Some(true));
    call_ok(
        "parameters.add",
        json!({ "name": "gap", "expression": "5 mm", "unit": "mm" }),
    );
    call_ok("materials.list", json!({}));

    let d = call_ok("documents.new", json!({ "kind": "drawing", "name": "D" }));
    let did = d["id"].as_u64().unwrap();
    let v = call_ok(
        "drawing.addBaseView",
        json!({ "source_doc_id": pid, "orientation": "front" }),
    );
    let vid = v["id"].as_u64().unwrap();
    let pv = call_ok("drawing.projectView", json!({ "view_id": vid }));
    assert!(pv["visible_count"].as_u64().unwrap() > 0);

    // Document lifecycle & commands.list.
    assert_eq!(
        call_ok("documents.active", json!({}))["id"].as_u64(),
        Some(did)
    );
    let list = call_ok("documents.list", json!({}));
    assert_eq!(list["documents"].as_array().unwrap().len(), 3);
    call_ok("documents.setActive", json!({ "document_id": pid }));
    assert_eq!(
        call_ok("documents.active", json!({}))["id"].as_u64(),
        Some(pid)
    );
    let cmds = call_ok("commands.list", json!({}));
    assert!(!cmds["commands"].as_array().unwrap().is_empty());

    // Error handling: unknown method + wrong document kind.
    assert!(host.call("unknown.method", b"{}").is_err());
    assert!(
        host.call(
            "parameters.list",
            serde_json::to_vec(&json!({ "document_id": did }))
                .unwrap()
                .as_slice()
        )
        .is_err()
    );
    assert!(
        host.call(
            "materials.list",
            serde_json::to_vec(&json!({ "document_id": did }))
                .unwrap()
                .as_slice()
        )
        .is_err()
    );
    assert!(
        host.call(
            "sketch.list",
            serde_json::to_vec(&json!({ "document_id": aid }))
                .unwrap()
                .as_slice()
        )
        .is_err()
    );
    assert!(
        host.call(
            "features.list",
            serde_json::to_vec(&json!({ "document_id": aid }))
                .unwrap()
                .as_slice()
        )
        .is_err()
    );
    assert!(
        host.call(
            "assembly.list",
            serde_json::to_vec(&json!({ "document_id": pid }))
                .unwrap()
                .as_slice()
        )
        .is_err()
    );
    assert!(
        host.call(
            "drawing.listSheets",
            serde_json::to_vec(&json!({ "document_id": pid }))
                .unwrap()
                .as_slice()
        )
        .is_err()
    );

    // Save & reopen Assembly + Drawing packages and close documents.
    let mut files = MemoryDocumentFiles::new();
    {
        let mut ws = host.workspace_mut();
        let a_doc = oblikovati_foundation::DocumentId::try_new(aid).unwrap();
        let d_doc = oblikovati_foundation::DocumentId::try_new(did).unwrap();
        ws.save_package(a_doc, &mut files, Path::new("/tmp/A.opd"))
            .unwrap();
        ws.save_package(d_doc, &mut files, Path::new("/tmp/D.opd"))
            .unwrap();
        assert_eq!(
            ws.document(a_doc).unwrap().path(),
            Some(Path::new("/tmp/A.opd"))
        );
        let a2 = ws
            .open_package(&mut files, Path::new("/tmp/A.opd"))
            .unwrap();
        let d2 = ws
            .open_package(&mut files, Path::new("/tmp/D.opd"))
            .unwrap();
        assert_eq!(ws.document(a2).unwrap().kind(), DocumentKind::Assembly);
        assert_eq!(ws.document(d2).unwrap().kind(), DocumentKind::Drawing);
        ws.commit_document(a2, "AsmCommit").unwrap();
        ws.undo_document(a2).unwrap();
        ws.redo_document(a2).unwrap();
        ws.commit_document(d2, "DwgCommit").unwrap();
        ws.undo_document(d2).unwrap();
        ws.redo_document(d2).unwrap();
    }
    call_ok("documents.close", json!({ "document_id": did }));
    let _ws_default = Workspace::default();
}
