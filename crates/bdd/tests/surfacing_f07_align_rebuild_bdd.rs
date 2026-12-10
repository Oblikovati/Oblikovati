// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for `#4254` (F07: Surface Continuity Alignment,
//! Rebuild & Fairing) against the real native `oblikovati` desktop window.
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

fn cubic_patch(x0: f64, z_bump: f64) -> Value {
    let mut rows = Vec::new();
    for ui in 0..4 {
        let mut row = Vec::new();
        for vi in 0..4 {
            let x = x0 + (ui as f64) * 2.0;
            let y = (vi as f64) * 2.0;
            let z = if ui == 1 || ui == 2 { z_bump } else { 0.0 };
            row.push(json!([x, y, z]));
        }
        rows.push(Value::Array(row));
    }
    json!({
        "uDegree": 3,
        "vDegree": 3,
        "uKnots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        "cvGrid": rows
    })
}

#[test]
fn live_surfacing_f07_align_rebuild_fair_undo_and_reopen() {
    let dir = TempDir::new().expect("tempdir");
    let part_path = dir.path().join("f07-align-rebuild-live.opd");
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");

    let doc = call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "LiveF07AlignRebuild" }),
    );
    let doc_id = doc["id"].as_u64().expect("part id");

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "alignSurface",
            "args": {
                "name": "LiveG2Align",
                "masterSurface": cubic_patch(0.0, 0.2),
                "masterEdge": "uMax",
                "slaveSurface": cubic_patch(6.0, 0.6),
                "slaveEdge": "uMin",
                "continuity": "g2Curvature"
            }
        }),
    );

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "rebuildSurface",
            "args": {
                "name": "LiveRebuild",
                "baseSurface": cubic_patch(0.0, 0.3),
                "uDegree": 3,
                "vDegree": 3,
                "uSpans": 2,
                "vSpans": 2
            }
        }),
    );

    let fair = call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "fairSurface",
            "args": {
                "name": "LiveFair",
                "baseSurface": cubic_patch(0.0, 0.5),
                "smoothingFactor": 0.4,
                "iterations": 8,
                "lockBoundary": true
            }
        }),
    );
    let fair_id = fair["id"].as_u64().expect("fair id");
    assert_eq!(
        call(&proc, METHOD_FEATURES_GET, json!({ "id": fair_id }))["feature"]["name"],
        "LiveFair"
    );

    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(
        proc.call_wire(
            METHOD_FEATURES_GET,
            serde_json::to_vec(&json!({ "id": fair_id }))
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
        call(&proc, METHOD_FEATURES_GET, json!({ "id": fair_id }))["feature"]["name"],
        "LiveFair"
    );
}
