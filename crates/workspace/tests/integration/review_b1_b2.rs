// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for review items `B1` (cut-edge provenance & non-destructive refresh)
//! and `B2` (explicit grouped wire transactions: `transaction.begin` .. `end` / `abort`).

use oblikovati_api::{client::Caller, wire::ProjectGeometryResult};
use oblikovati_foundation::{DocumentGuid, DocumentId, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{DomainEvent, Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct SeqGuids(u64);

impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("99990000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call_ok(caller: &dyn Caller, method: &str, args: Value) -> Value {
    let raw = caller
        .call(method, serde_json::to_string(&args).unwrap().as_bytes())
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&raw).unwrap()
}

fn add_rect_mm(host: &dyn Caller, sid: i64, w: f64, h: f64) {
    let (w, h) = (w / 10.0, h / 10.0);
    for [a, b] in [
        [[0.0, 0.0], [w, 0.0]],
        [[w, 0.0], [w, h]],
        [[w, h], [0.0, h]],
        [[0.0, h], [0.0, 0.0]],
    ] {
        call_ok(
            host,
            "sketch.addEntity",
            json!({"sketchIndex": sid, "kind": "line", "points": [a, b]}),
        );
    }
}

#[test]
fn b1_workplane_authored_sketch_survives_update_without_wipe_or_undo_pollution() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let (pid, wp, sk_wp) = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        let pid = call_ok(
            &host,
            "documents.create",
            json!({"type": "part", "name": "B1"}),
        )["id"]
            .as_u64()
            .unwrap();
        call_ok(
            &host,
            "parameters.add",
            json!({"name": "r0", "expression": "5 mm"}),
        );
        let sk0 = call_ok(&host, "sketch.create", json!({"plane": "xy"}))["sketchIndex"]
            .as_i64()
            .unwrap();
        add_rect_mm(&host, sk0, 40.0, 30.0);
        call_ok(
            &host,
            "features.add",
            json!({"kind": "extrude", "args": {"sketchIndex": sk0, "distance": "20 mm"}}),
        );
        let wp = call_ok(
            &host,
            "workPlanes.create",
            json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "10 mm"}),
        )["index"]
            .as_i64()
            .unwrap();
        let sk_wp = call_ok(&host, "sketch.create", json!({"workPlaneIndex": wp}))["sketchIndex"]
            .as_i64()
            .unwrap();
        add_rect_mm(&host, sk_wp, 20.0, 15.0);
        call_ok(
            &host,
            "sketch.addEntity",
            json!({"sketchIndex": sk_wp, "kind": "circle", "points": [[1.0, 0.75]], "radius": "r0"}),
        );
        call_ok(
            &host,
            "documents.saveAs",
            json!({"document": pid, "newFullDocumentName": "/b1.opd"}),
        );
        let before_hist =
            call_ok(&host, "transaction.history", json!({"document": pid}))["entries"]
                .as_array()
                .unwrap()
                .len();
        call_ok(&host, "documents.update", json!({}));
        let after_hist = call_ok(&host, "transaction.history", json!({"document": pid}))["entries"]
            .as_array()
            .unwrap()
            .len();
        assert_eq!(
            before_hist, after_hist,
            "documents.update must push 0 Undo entries"
        );
        let ents = call_ok(&host, "sketch.entities", json!({"sketchIndex": sk_wp}))["entities"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|item| item["kind"] != "point")
            .count();
        assert_eq!(
            ents, 5,
            "4 rectangle lines + 1 circle must survive documents.update"
        );
        let dims = call_ok(&host, "sketch.dimensions", json!({"sketchIndex": sk_wp}))["dimensions"]
            .as_array()
            .unwrap()
            .len();
        assert_eq!(dims, 1, "radius dimension must survive documents.update");
        (pid, wp, sk_wp)
    };
    let doc_id = DocumentId::new(pid).unwrap();
    assert!(
        !ws.document(doc_id).unwrap().is_dirty(),
        "clean saved document must stay clean after documents.update"
    );

    // Explicit sketch.projectCutEdges preserves authored geometry and encodes ProjectGeometryResult.
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        let raw = host
            .call(
                "sketch.projectCutEdges",
                serde_json::to_string(&json!({"sketchIndex": sk_wp}))
                    .unwrap()
                    .as_bytes(),
            )
            .unwrap();
        let proj: ProjectGeometryResult = serde_json::from_slice(&raw).unwrap();
        assert!(proj.healthy);
        assert!(!proj.created.unwrap_or_default().is_empty());
        let after_proj =
            call_ok(&host, "sketch.entities", json!({"sketchIndex": sk_wp}))["entities"]
                .as_array()
                .unwrap()
                .len();
        assert!(
            after_proj > 5,
            "projectCutEdges must append, not wipe authored geometry"
        );
        // Move the work plane, save clean, then documents.update must refresh cut edges cleanly.
        call_ok(
            &host,
            "workPlanes.redefine",
            json!({"index": wp, "scalars": [{"index": 0, "value": "14 mm"}]}),
        );
        call_ok(&host, "documents.save", json!({"document": pid}));
        let hist_before =
            call_ok(&host, "transaction.history", json!({"document": pid}))["entries"]
                .as_array()
                .unwrap()
                .len();
        call_ok(&host, "documents.update", json!({}));
        let hist_after = call_ok(&host, "transaction.history", json!({"document": pid}))["entries"]
            .as_array()
            .unwrap()
            .len();
        assert_eq!(hist_before, hist_after);
        let after_sync =
            call_ok(&host, "sketch.entities", json!({"sketchIndex": sk_wp}))["entities"]
                .as_array()
                .unwrap()
                .len();
        assert!(
            after_sync > 5,
            "authored entities must survive cut-edge refresh"
        );
    }
    assert!(
        !ws.document(doc_id).unwrap().is_dirty(),
        "cut-edge refresh during documents.update must not dirty a saved document"
    );
}

#[test]
fn b2_grouped_wire_transaction_commits_atomically_and_aborts_cleanly() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let mut sub = ws.events().subscribe();
    let pid = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        let pid = call_ok(
            &host,
            "documents.create",
            json!({"type": "part", "name": "B2"}),
        )["id"]
            .as_u64()
            .unwrap();
        call_ok(
            &host,
            "parameters.add",
            json!({"name": "depth", "expression": "10 mm"}),
        );
        pid
    };
    let _ = ws.events().drain_for(&mut sub);
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        call_ok(&host, "transaction.begin", json!({"label": "BuildBox"}));
        call_ok(
            &host,
            "parameters.set",
            json!({"name": "depth", "expression": "25 mm"}),
        );
        let sk = call_ok(&host, "sketch.create", json!({"plane": "xy"}))["sketchIndex"]
            .as_i64()
            .unwrap();
        add_rect_mm(&host, sk, 40.0, 30.0);
        call_ok(
            &host,
            "features.add",
            json!({"kind": "extrude", "args": {"sketchIndex": sk, "distance": "depth"}}),
        );
    }
    assert!(
        ws.events()
            .drain_for(&mut sub)
            .iter()
            .all(|e| !matches!(e, DomainEvent::DocumentCommitted { .. }))
    );
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        call_ok(&host, "transaction.end", json!({}));
    }
    let committed = ws
        .events()
        .drain_for(&mut sub)
        .into_iter()
        .filter(|e| matches!(e, DomainEvent::DocumentCommitted { .. }))
        .count();
    assert_eq!(committed, 1);

    let doc_id = DocumentId::new(pid).unwrap();
    assert_eq!(
        ws.document(doc_id)
            .unwrap()
            .as_part()
            .unwrap()
            .document()
            .features()
            .features()
            .len(),
        1
    );
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        call_ok(&host, "transaction.undo", json!({}));
        assert_eq!(
            call_ok(&host, "parameters.get", json!({"name": "depth"}))["expression"],
            "10 mm"
        );
    }
    assert_eq!(
        ws.document(doc_id)
            .unwrap()
            .as_part()
            .unwrap()
            .document()
            .features()
            .features()
            .len(),
        0
    );

    let _ = ws.events().drain_for(&mut sub);
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        call_ok(&host, "transaction.begin", json!({"label": "Discard"}));
        call_ok(
            &host,
            "parameters.set",
            json!({"name": "depth", "expression": "99 mm"}),
        );
        call_ok(&host, "sketch.create", json!({"plane": "xz"}));
        call_ok(&host, "transaction.abort", json!({}));
        assert_eq!(
            call_ok(&host, "parameters.get", json!({"name": "depth"}))["expression"],
            "10 mm"
        );
    }
    assert!(
        ws.events()
            .drain_for(&mut sub)
            .iter()
            .all(|e| !matches!(e, DomainEvent::DocumentCommitted { .. }))
    );
}
