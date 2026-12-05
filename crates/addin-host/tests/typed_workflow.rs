// SPDX-License-Identifier: GPL-2.0-only
//! Native C-ABI callback binding + `WorkspaceHost` parity tests (T09 #4272).

use oblikovati_addin_host::HostCallbackBinding;
use oblikovati_api::client::Caller;
use oblikovati_workspace::{
    WorkspaceHost,
    dispatch::{DispatchWakeup, owner_dispatch},
};
use serde_json::{Value, json};
use std::{
    sync::{
        Arc,
        mpsc::{self, Sender},
    },
    thread,
    time::Duration,
};

struct WakeSignal(Sender<()>);
impl DispatchWakeup for WakeSignal {
    fn wake(&self) -> Result<(), String> {
        self.0.send(()).map_err(|e| e.to_string())
    }
}

#[test]
fn addin_callback_binding_executes_unified_workspace_host_modeling_methods() {
    let (signal, awake) = mpsc::channel();
    let (mut owner, queued) = owner_dispatch(8, Duration::from_secs(5), WakeSignal(signal));
    let binding = HostCallbackBinding::install(Arc::new(queued.clone())).unwrap();
    let host = WorkspaceHost::default();

    let worker = thread::spawn(move || {
        let call = |method: &str, args: Value| -> Value {
            let req = serde_json::to_vec(&args).unwrap();
            let rep = queued.call(method, &req).unwrap();
            serde_json::from_slice(&rep).unwrap()
        };
        call(
            "documents.new",
            json!({ "kind": "part", "name": "AddInPart" }),
        );
        let ext = call(
            "features.add",
            json!({ "kind": "extrude", "distance_cm": 2.0 }),
        );
        let loft = call(
            "features.add",
            json!({ "kind": "KIND_LOFT", "width_cm": 1.5, "depth_cm": 1.5, "height_cm": 1.5 }),
        );
        let got = call("features.get", json!({ "id": loft["id"] }));
        assert_eq!(got["kind"].as_str(), Some("Loft"));
        call(
            "features.edit",
            json!({ "id": ext["id"], "distance_cm": 3.0 }),
        );
        let bodies = call("body.list", json!({}));
        assert!(bodies["bodies"].as_array().unwrap().len() >= 2);
        let search = call("ui.search", json!({ "query": "Extrude" }));
        assert!(!search["commands"].as_array().unwrap().is_empty());
        call("commands.execute", json!({ "id": "Create.Extrude" }));
        let repl = call("commandLine.submit", json!({ "line": "E" }));
        assert!(repl["error"].as_str().unwrap_or("").is_empty());
        bodies["bodies"].as_array().unwrap().len()
    });

    while !worker.is_finished() {
        let _ = awake.recv_timeout(Duration::from_millis(10));
        let _ = owner.drain(16, &host).unwrap();
    }
    let _ = owner.drain(16, &host).unwrap();
    assert!(worker.join().unwrap() >= 2);
    assert_eq!(binding.buffer_counts().outstanding, 0);
    binding.close();
    owner.close();
}
