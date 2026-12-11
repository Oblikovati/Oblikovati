// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for `#4256` (F09: Precision Locators, Deviation & Measurement Tools)
//! against the real native `oblikovati` desktop window.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    METHOD_BODY_EDGE_EVALUATE, METHOD_BODY_LIST, METHOD_BODY_LOCATE_USING_POINT,
    METHOD_BODY_MINIMUM_DISTANCE, METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD,
    METHOD_INSPECT_DEVIATION_MAP,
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
fn live_surfacing_f09_deviation_map_edge_curvature_and_locators() {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");

    call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "LiveF09Locators" }),
    );
    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfacePrimitive",
            "args": { "name": "LivePlaneA", "primitive": "plane", "width": 4.0, "height": 4.0 }
        }),
    );
    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfacePrimitive",
            "args": {
                "name": "LivePlaneB",
                "primitive": "plane",
                "origin": [0.0, 0.0, 0.75],
                "width": 4.0,
                "height": 4.0
            }
        }),
    );

    let bodies = call(&proc, METHOD_BODY_LIST, json!({}));
    let list = bodies["bodies"].as_array().expect("bodies");
    assert_eq!(list.len(), 2);

    let dev = call(
        &proc,
        METHOD_INSPECT_DEVIATION_MAP,
        json!({
            "sourceBodyKey": list[0]["key"],
            "targetBodyKey": list[1]["key"],
            "sampleDensity": 4
        }),
    );
    assert!(
        (dev["maxDeviation"].as_f64().unwrap() - 0.75).abs() < 1e-4,
        "{dev}"
    );

    let edge = call(
        &proc,
        METHOD_BODY_EDGE_EVALUATE,
        json!({ "bodyIndex": 0, "edgeIndex": 0, "mode": "curvature" }),
    );
    assert!(
        edge["curvatures"][0].as_f64().unwrap().abs() < 1e-4,
        "{edge}"
    );

    let loc = call(
        &proc,
        METHOD_BODY_LOCATE_USING_POINT,
        json!({
            "bodyIndex": 0,
            "point": [0.0, 0.0, 0.01],
            "entityKind": "face",
            "proximityTolerance": 0.05
        }),
    );
    assert_eq!(loc["found"], true, "{loc}");

    let dist = call(
        &proc,
        METHOD_BODY_MINIMUM_DISTANCE,
        json!({ "bodyIndex": 0, "points": [0.0, 0.0, 3.0], "radius": 0.0 }),
    );
    assert!(
        (dist["distance"].as_f64().unwrap() - 3.0).abs() < 1e-4,
        "{dist}"
    );
}
