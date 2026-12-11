// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for `#4259` (F12: Deformation Rigs, FFD Lattices &
//! Global Space Deformers) against the real native `oblikovati` desktop window.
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
fn live_surfacing_f12_ffd_and_bend_deform_with_undo_redo() {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");

    call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "LiveF12Deform" }),
    );
    let mut cv_grid = Vec::new();
    for iu in 0..4 {
        let mut row = Vec::new();
        for iv in 0..4 {
            row.push([iu as f64 * 2.0, iv as f64 * 2.0, 0.0]);
        }
        cv_grid.push(row);
    }
    let base = json!({
        "uDegree": 3,
        "vDegree": 3,
        "uKnots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        "cvGrid": cv_grid,
        "weights": vec![[1.0_f64; 4]; 4]
    });

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "latticeFfd",
            "args": {
                "name": "LiveFfd",
                "baseSurface": base,
                "magnitude": 0.5,
                "axis": 0,
                "latticeCounts": [3, 3, 2]
            }
        }),
    );
    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "bendDeform",
            "args": { "name": "LiveBend", "baseSurface": base, "magnitude": 20.0, "axis": 0 }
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
