// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for `#4253` (F06: Surface Trimming & Extending)
//! against the real native `oblikovati` desktop window.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_OPEN, METHOD_DOCUMENTS_SAVE_AS, METHOD_FEATURES_ADD,
    METHOD_FEATURES_GET, METHOD_TRANSACTION_REDO, METHOD_TRANSACTION_UNDO,
};
use oblikovati_bdd::{AppProcess, LaunchMode};
use serde_json::{Value, json};
use tempfile::TempDir;

fn call(proc: &AppProcess, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|e| panic!("live {method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

fn planar_patch() -> Value {
    json!({
        "uDegree": 1,
        "vDegree": 1,
        "uKnots": [0.0, 0.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 1.0, 1.0],
        "cvGrid": [
            [[0.0, 0.0, 0.0], [0.0, 6.0, 0.0]],
            [[8.0, 0.0, 0.0], [8.0, 6.0, 0.0]]
        ]
    })
}

#[test]
fn live_surfacing_f06_trim_and_extend_undo_and_reopen() {
    let dir = TempDir::new().expect("tempdir");
    let part_path = dir.path().join("f06-trim-extend-live.opd");
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");

    let doc = call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "LiveF06TrimExtend" }),
    );
    let doc_id = doc["id"].as_u64().expect("part id");

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "trimSurface",
            "args": {
                "name": "LiveUvTrim",
                "baseSurface": planar_patch(),
                "tool": {
                    "kind": "uvLoop",
                    "params": {
                        "uvLoop": [
                            [0.2, 0.2],
                            [0.8, 0.2],
                            [0.8, 0.8],
                            [0.2, 0.8],
                            [0.2, 0.2]
                        ]
                    }
                },
                "keep": "keepInside"
            }
        }),
    );

    let ext = call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "extendSurface",
            "args": {
                "name": "LiveExtend",
                "baseSurface": planar_patch(),
                "edge": "uMax",
                "distance": 2.0,
                "mode": "extrapolate"
            }
        }),
    );
    let ext_id = ext["id"].as_u64().expect("extend id");
    assert_eq!(
        call(&proc, METHOD_FEATURES_GET, json!({ "id": ext_id }))["feature"]["name"],
        "LiveExtend"
    );

    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(
        proc.call_wire(
            METHOD_FEATURES_GET,
            serde_json::to_vec(&json!({ "id": ext_id }))
                .unwrap()
                .as_slice(),
        )
        .is_err()
    );
    call(&proc, METHOD_TRANSACTION_REDO, json!({}));

    call(
        &proc,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "document": doc_id, "newFullDocumentName": part_path.to_str().unwrap() }),
    );
    call(
        &proc,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": part_path.to_str().unwrap() }),
    );
    assert_eq!(
        call(&proc, METHOD_FEATURES_GET, json!({ "id": ext_id }))["feature"]["name"],
        "LiveExtend"
    );
}
