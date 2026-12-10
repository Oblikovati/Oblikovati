// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for `#4251` (F04: Primary Surface Generation — rail, square,
//! surfaceRevolve, surfacePrimitive, setPlanar, surfaceOffset) against the live `oblikovati` window.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_OPEN, METHOD_DOCUMENTS_SAVE_AS, METHOD_FEATURES_ADD,
    METHOD_FEATURES_GET, METHOD_TRANSACTION_REDO, METHOD_TRANSACTION_UNDO,
};
use oblikovati_bdd::{AppProcess, LaunchMode};
use serde_json::{Value, json};
use std::f64::consts::PI;
use tempfile::TempDir;

fn call(proc: &AppProcess, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|e| panic!("live {method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

fn line_curve(a: [f64; 3], b: [f64; 3]) -> Value {
    json!({
        "degree": 1,
        "knots": [0.0, 0.0, 1.0, 1.0],
        "controlPoints": [a, b],
        "weights": [1.0, 1.0]
    })
}

#[test]
fn live_surfacing_f04_primary_surfaces_rail_square_revolve_primitives_and_reopen() {
    let dir = TempDir::new().expect("tempdir");
    let part_path = dir.path().join("f04-primary-live.opd");
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");

    let doc = call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "LiveF04Primary" }),
    );
    let doc_id = doc["id"].as_u64().expect("part id");

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "rail",
            "args": {
                "name": "LiveBiRail",
                "profile": line_curve([0.0, 0.0, 0.0], [0.0, 4.0, 0.0]),
                "rail1": line_curve([0.0, 0.0, 0.0], [6.0, 0.0, 0.5]),
                "rail2": line_curve([0.0, 4.0, 0.0], [6.0, 4.0, 0.5])
            }
        }),
    );

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "square",
            "args": {
                "name": "LiveSquare",
                "c0": line_curve([0.0, 0.0, 0.0], [4.0, 0.0, 0.0]),
                "c1": line_curve([0.0, 4.0, 0.0], [4.0, 4.0, 0.0]),
                "d0": line_curve([0.0, 0.0, 0.0], [0.0, 4.0, 0.0]),
                "d1": line_curve([4.0, 0.0, 0.0], [4.0, 4.0, 0.0])
            }
        }),
    );

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfaceRevolve",
            "args": {
                "name": "LiveRevolve",
                "profile": line_curve([2.0, 0.0, 0.0], [3.0, 0.0, 4.0]),
                "axisOrigin": [0.0, 0.0, 0.0],
                "axisDir": [0.0, 0.0, 1.0],
                "angleRad": PI
            }
        }),
    );

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfacePrimitive",
            "args": { "name": "LiveCylinder", "primitive": "cylinder", "radius": 3.0, "height": 6.0 }
        }),
    );

    let offset = call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfaceOffset",
            "args": {
                "name": "LiveOffset",
                "baseSurface": {
                    "uDegree": 1,
                    "vDegree": 1,
                    "uKnots": [0.0, 0.0, 1.0, 1.0],
                    "vKnots": [0.0, 0.0, 1.0, 1.0],
                    "cvGrid": [
                        [[0.0, 0.0, 0.0], [0.0, 4.0, 0.0]],
                        [[6.0, 0.0, 0.0], [6.0, 4.0, 0.0]]
                    ]
                },
                "distance": 1.0
            }
        }),
    );
    let offset_id = offset["id"].as_u64().expect("offset id");
    assert_eq!(
        call(&proc, METHOD_FEATURES_GET, json!({ "id": offset_id }))["feature"]["name"],
        "LiveOffset"
    );

    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(
        proc.call_wire(
            METHOD_FEATURES_GET,
            serde_json::to_vec(&json!({ "id": offset_id }))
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
        call(&proc, METHOD_FEATURES_GET, json!({ "id": offset_id }))["feature"]["name"],
        "LiveOffset"
    );
}
