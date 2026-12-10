// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for `#4252` (F05: Class-A surfaceFillet, freeformBlend,
//! and automotive flange) against the real native `oblikovati` desktop window.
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

fn patch_xy() -> Value {
    json!({
        "uDegree": 1,
        "vDegree": 1,
        "uKnots": [0.0, 0.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 1.0, 1.0],
        "cvGrid": [
            [[0.0, 0.0, 0.0], [0.0, 8.0, 0.0]],
            [[6.0, 0.0, 0.0], [6.0, 8.0, 0.0]]
        ]
    })
}

fn patch_xz() -> Value {
    json!({
        "uDegree": 1,
        "vDegree": 1,
        "uKnots": [0.0, 0.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 1.0, 1.0],
        "cvGrid": [
            [[0.0, 0.0, 0.0], [0.0, 8.0, 0.0]],
            [[0.0, 0.0, 6.0], [0.0, 8.0, 6.0]]
        ]
    })
}

fn patch_offset_x() -> Value {
    json!({
        "uDegree": 1,
        "vDegree": 1,
        "uKnots": [0.0, 0.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 1.0, 1.0],
        "cvGrid": [
            [[9.0, 0.0, 1.0], [9.0, 8.0, 1.0]],
            [[14.0, 0.0, 1.0], [14.0, 8.0, 1.0]]
        ]
    })
}

#[test]
fn live_surfacing_f05_fillets_blends_flanges_undo_and_reopen() {
    let dir = TempDir::new().expect("tempdir");
    let part_path = dir.path().join("f05-fillets-live.opd");
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");

    let doc = call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "LiveF05Fillets" }),
    );
    let doc_id = doc["id"].as_u64().expect("part id");

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfaceFillet",
            "args": {
                "name": "LiveG2Fillet",
                "spec": {
                    "surfaceA": patch_xy(),
                    "surfaceB": patch_xz(),
                    "mode": "g2Curvature",
                    "radius": 1.2,
                    "formFactor": 1.0,
                    "continuity": "g2Curvature",
                    "flipNormalB": true
                }
            }
        }),
    );

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "freeformBlend",
            "args": {
                "name": "LiveG2Blend",
                "surfaceA": patch_xy(),
                "edgeA": "uMax",
                "surfaceB": patch_offset_x(),
                "edgeB": "uMin",
                "continuity": "g2Curvature"
            }
        }),
    );

    let flange = call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "flange",
            "args": {
                "name": "LiveDraftFlange",
                "baseSurface": patch_xy(),
                "edge": "uMax",
                "draftAngleDeg": 8.0,
                "length": 1.5
            }
        }),
    );
    let flange_id = flange["id"].as_u64().expect("flange id");
    assert_eq!(
        call(&proc, METHOD_FEATURES_GET, json!({ "id": flange_id }))["feature"]["name"],
        "LiveDraftFlange"
    );

    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(
        proc.call_wire(
            METHOD_FEATURES_GET,
            serde_json::to_vec(&json!({ "id": flange_id }))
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
        call(&proc, METHOD_FEATURES_GET, json!({ "id": flange_id }))["feature"]["name"],
        "LiveDraftFlange"
    );
}
