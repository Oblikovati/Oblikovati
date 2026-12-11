// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for `#4258` (F11: Hybrid Mesh Processing, Scan Repair
//! & Mesh-to-NURBS) against the real native `oblikovati` desktop window.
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
fn live_surfacing_f11_mesh_smooth_and_fit_nurbs_with_undo_redo() {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");

    call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "LiveF11Mesh" }),
    );
    let mut vertices = Vec::new();
    for iy in 0..4 {
        for ix in 0..4 {
            let z = if (ix == 1 || ix == 2) && (iy == 1 || iy == 2) {
                0.3
            } else {
                0.0
            };
            vertices.push([ix as f64, iy as f64, z]);
        }
    }
    let mut triangles = Vec::new();
    for iy in 0..3 {
        for ix in 0..3 {
            let a = iy * 4 + ix;
            triangles.push([a, a + 1, a + 5]);
            triangles.push([a, a + 5, a + 4]);
        }
    }
    let mesh = json!({ "vertices": vertices, "triangles": triangles });

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "meshSmooth",
            "args": { "name": "LiveSmooth", "mesh": mesh, "iterations": 2, "factor": 0.45 }
        }),
    );
    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "fitNurbsFromMesh",
            "args": { "name": "LiveFit", "mesh": mesh, "iterations": 3, "factor": 3.0 }
        }),
    );
    assert_eq!(
        call(&proc, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(
        call(&proc, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    call(&proc, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&proc, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}
