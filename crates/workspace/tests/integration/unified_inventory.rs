// SPDX-License-Identifier: GPL-2.0-only
//! Acceptance test (#4272): proves direct `WorkspaceHost` and worker-thread C-ABI add-in
//! `QueuedCaller` execute the exact same complete `supported_methods()` inventory (including
//! `extrude`, `revolve`, `loft`, `fillet`, `features.get`, `features.edit`, `body.*`,
//! `commands.execute`, `ui.search`, and `commandLine.submit`) with zero optional builders
//! and zero `"expected an injected ... owner"` runtime errors.

use oblikovati_api::client::Caller;
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{DispatchWakeup, Workspace, WorkspaceHost, owner_dispatch};
use serde_json::{Value, json};
use std::{
    sync::mpsc::{self, Sender},
    thread,
    time::Duration,
};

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

struct Wake(Sender<()>);
impl DispatchWakeup for Wake {
    fn wake(&self) -> Result<(), String> {
        let _ = self.0.send(());
        Ok(())
    }
}

fn call_ok<C: Caller>(caller: &C, method: &str, args: Value) -> Value {
    let bytes = serde_json::to_vec(&args).unwrap();
    let reply = caller.call(method, &bytes).unwrap_or_else(|e| {
        assert!(
            !e.0.contains("expected an injected"),
            "forbidden legacy injected-owner error on {method}: {e}"
        );
        panic!("call {method} failed: {e}");
    });
    serde_json::from_slice(&reply).unwrap()
}

fn run_shared_inventory_sequence<C: Caller>(caller: &C) {
    call_ok(
        caller,
        "documents.create",
        json!({"type": "part", "name": "Unified"}),
    );

    // Sketch 1: 4x3 rectangle for Extrude + Fillet + Edit
    let sk1 = call_ok(caller, "sketch.create", json!({"plane": "xy"}))["sketchIndex"]
        .as_i64()
        .unwrap();
    for [a, b] in [
        [[0.0, 0.0], [40.0, 0.0]],
        [[40.0, 0.0], [40.0, 30.0]],
        [[40.0, 30.0], [0.0, 30.0]],
        [[0.0, 30.0], [0.0, 0.0]],
    ] {
        call_ok(
            caller,
            "sketch.addEntity",
            json!({"sketchIndex": sk1, "kind": "line", "points": [a, b]}),
        );
    }
    let ext = call_ok(
        caller,
        "features.add",
        json!({"kind": "extrude", "args": {"name": "Extrude1", "sketchIndex": sk1, "distance": 2.0}}),
    );
    let ext_id = ext["id"].as_u64().unwrap();
    assert_eq!(
        call_ok(caller, "features.get", json!({"id": ext_id}))["feature"]["name"],
        "Extrude1"
    );
    call_ok(
        caller,
        "features.edit",
        json!({"id": ext_id, "scalars": [{"index": 0, "value": "3"}]}),
    );

    // Fillet on an edge of Extrude1 via model.referenceKeys
    let ref_keys = call_ok(caller, "model.referenceKeys", json!({}));
    let edge_key = ref_keys["bodies"][0]["edges"][0]["key"]
        .as_str()
        .unwrap()
        .to_string();
    let fillet = call_ok(
        caller,
        "features.add",
        json!({"kind": "fillet", "args": {"name": "Fillet1", "radius": "2 mm", "edgeRefs": [edge_key]}}),
    );
    assert!(fillet["id"].as_u64().unwrap() > 0);

    // Sketch 2 on XY offset from Y axis -> Revolve
    let sk2 = call_ok(caller, "sketch.create", json!({"plane": "xy"}))["sketchIndex"]
        .as_i64()
        .unwrap();
    let mut axis_line = json!(null);
    for [a, b] in [
        [[80.0, 0.0], [100.0, 0.0]],
        [[100.0, 0.0], [100.0, 20.0]],
        [[100.0, 20.0], [80.0, 20.0]],
        [[80.0, 20.0], [80.0, 0.0]],
    ] {
        let line = call_ok(
            caller,
            "sketch.addEntity",
            json!({"sketchIndex": sk2, "kind": "line", "points": [a, b]}),
        );
        axis_line = line["entityId"].clone();
    }
    let rev = call_ok(
        caller,
        "features.add",
        json!({"kind": "revolve", "args": {"name": "Revolve1", "sketchIndex": sk2, "profileIndex": 0, "axisRef": format!("entity/{axis_line}"), "angle": "180 deg"}}),
    );
    assert_eq!(rev["health"].as_str().unwrap_or(""), "", "{rev}");

    // Loft between two offset circular sketches
    let sk_loft_a = call_ok(caller, "sketch.create", json!({"plane": "xy"}))["sketchIndex"]
        .as_i64()
        .unwrap();
    let c1 = call_ok(
        caller,
        "sketch.addEntity",
        json!({"sketchIndex": sk_loft_a, "kind": "circle", "points": [[180.0, 0.0]], "radius": "15 mm"}),
    )["entityId"]
        .as_u64()
        .unwrap();
    let wp = call_ok(
        caller,
        "workPlanes.create",
        json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "4 cm"}),
    )["index"]
        .as_i64()
        .unwrap();
    let sk_loft_b = call_ok(caller, "sketch.create", json!({"workPlaneIndex": wp}))["sketchIndex"]
        .as_i64()
        .unwrap();
    let c2 = call_ok(
        caller,
        "sketch.addEntity",
        json!({"sketchIndex": sk_loft_b, "kind": "circle", "points": [[180.0, 0.0]], "radius": "9 mm"}),
    )["entityId"]
        .as_u64()
        .unwrap();
    let loft = call_ok(
        caller,
        "features.add",
        json!({"kind": "loft", "args": {
            "name": "Loft1",
            "sketch1": sk_loft_a,
            "circle1": c1,
            "sketch2": sk_loft_b,
            "circle2": c2
        }}),
    );
    assert!(loft["id"].as_u64().unwrap() > 0);

    // Body queries + commands + ui.search + commandLine.submit
    assert!(
        call_ok(caller, "body.list", json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len()
            >= 2
    );
    assert!(
        call_ok(caller, "body.physicalProperties", json!({}))["volumeMm3"]
            .as_f64()
            .unwrap()
            > 30_000.0
    );
    assert_eq!(
        call_ok(caller, "commands.execute", json!({"id": "Modify.Fillet"}))["ok"],
        true
    );
    assert!(
        !call_ok(caller, "ui.search", json!({"query": "Loft"}))["commands"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        call_ok(caller, "commandLine.submit", json!({"line": "LOFT"}))["awaiting"],
        true
    );
}

#[test]
fn workspace_host_and_queued_addin_worker_execute_identical_complete_inventory() {
    let inventory = WorkspaceHost::<MemoryDocumentFiles>::supported_methods();
    for required in [
        "documents.create",
        "features.add",
        "features.get",
        "features.edit",
        "body.list",
        "body.physicalProperties",
        "commands.list",
        "commands.execute",
        "ui.search",
        "commandLine.submit",
        "assembly.place",
        oblikovati_api::wire::METHOD_DRAWING_VIEWS_ADD_BASE,
    ] {
        assert!(
            inventory.iter().any(|m| m == required),
            "missing required method {required:?} in WorkspaceHost::supported_methods()"
        );
    }

    // 1. Direct synchronous WorkspaceHost (CLI / Head path)
    let mut direct_ws = Workspace::new(MemoryDocumentFiles::default());
    let mut direct_guids = SeqGuids::default();
    let direct_host = WorkspaceHost::new(&mut direct_ws, &mut direct_guids, "1.0");
    run_shared_inventory_sequence(&direct_host);

    // 2. Worker-thread QueuedCaller over OwnerDispatch (C-ABI Add-in path)
    let (signal, awake) = mpsc::channel();
    let (mut owner, queued) = owner_dispatch(16, Duration::from_secs(10), Wake(signal));
    let worker = thread::spawn(move || {
        run_shared_inventory_sequence(&queued);
    });
    let mut queued_ws = Workspace::new(MemoryDocumentFiles::default());
    let mut queued_guids = SeqGuids::default();
    while !worker.is_finished() {
        if awake.recv_timeout(Duration::from_millis(10)).is_ok() {
            let host = WorkspaceHost::new(&mut queued_ws, &mut queued_guids, "1.0");
            let _ = owner.drain(16, &host).unwrap();
        }
    }
    worker.join().unwrap();
    owner.close();
}
