// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for `#4250` (F03: 3D NURBS CV curves, edit-point curves,
//! and surface section curves) against the real native `oblikovati` desktop window.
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

#[test]
fn live_surfacing_f03_curves_cv_edit_point_section_undo_and_reopen() {
    let dir = TempDir::new().expect("tempdir");
    let part_path = dir.path().join("f03-curves-live.opd");
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");

    let doc = call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "LiveF03Curves" }),
    );
    let doc_id = doc["id"].as_u64().expect("part id");

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "cvCurve",
            "args": {
                "name": "LiveCvCurve",
                "degree": 3,
                "controlPoints": [
                    [0.0, 0.0, 0.0],
                    [2.0, 1.0, 0.5],
                    [4.0, 1.5, 0.8],
                    [6.0, 0.0, 1.0]
                ]
            }
        }),
    );

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "editPointCurve",
            "args": {
                "name": "LiveEditPointCurve",
                "degree": 3,
                "editPoints": [
                    [0.0, 2.0, 0.0],
                    [2.0, 2.4, 0.3],
                    [4.0, 2.6, 0.6],
                    [6.0, 2.0, 0.9]
                ]
            }
        }),
    );

    let sec = call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "sectionCurve",
            "args": {
                "name": "LiveSectionCurve",
                "baseSurface": {
                    "uDegree": 1,
                    "vDegree": 1,
                    "uKnots": [0.0, 0.0, 1.0, 1.0],
                    "vKnots": [0.0, 0.0, 1.0, 1.0],
                    "cvGrid": [
                        [[0.0, 0.0, 0.0], [0.0, 6.0, 0.0]],
                        [[8.0, 0.0, 0.0], [8.0, 6.0, 0.0]]
                    ]
                },
                "planeOrigin": [4.0, 0.0, 0.0],
                "planeNormal": [1.0, 0.0, 0.0]
            }
        }),
    );
    let sec_id = sec["id"].as_u64().expect("section curve feature id");
    assert_eq!(
        call(&proc, METHOD_FEATURES_GET, json!({ "id": sec_id }))["feature"]["name"],
        "LiveSectionCurve"
    );

    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(
        proc.call_wire(
            METHOD_FEATURES_GET,
            serde_json::to_vec(&json!({ "id": sec_id }))
                .unwrap()
                .as_slice(),
        )
        .is_err()
    );
    call(&proc, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&proc, METHOD_FEATURES_GET, json!({ "id": sec_id }))["feature"]["name"],
        "LiveSectionCurve"
    );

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
        call(&proc, METHOD_FEATURES_GET, json!({ "id": sec_id }))["feature"]["name"],
        "LiveSectionCurve"
    );
}
