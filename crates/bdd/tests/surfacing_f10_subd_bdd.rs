// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for `#4257` (F10: Subdivision (SubD) Modeling & SubD-to-NURBS)
//! against the real native `oblikovati` desktop window.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    METHOD_BODY_LIST, METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_TRANSACTION_REDO,
    METHOD_TRANSACTION_UNDO,
};
use oblikovati_bdd::{AppProcess, LaunchMode};
use serde_json::{Value, json};

fn call(proc: &AppProcess, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|e| panic!("live {method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

#[test]
fn live_surfacing_f10_subd_cage_to_nurbs_and_undo_redo() {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");

    call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "LiveF10SubD" }),
    );
    let vertices = json!([
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0]
    ]);
    let faces = json!([
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [2, 3, 7, 6],
        [1, 2, 6, 5],
        [3, 0, 4, 7]
    ]);

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "subdSurface",
            "args": {
                "name": "LiveSubD",
                "vertices": vertices,
                "faces": faces,
                "subdivLevels": 2,
                "edgeCreases": [{ "v0": 4, "v1": 5, "sharpness": 0.75 }]
            }
        }),
    );

    let bodies = call(&proc, METHOD_BODY_LIST, json!({}));
    assert_eq!(bodies["bodies"].as_array().unwrap().len(), 1);
    assert!(bodies["bodies"][0]["faces"].as_i64().unwrap() >= 6);

    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(
        call(&proc, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .is_none_or(|b| b.is_empty())
    );
    call(&proc, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&proc, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
