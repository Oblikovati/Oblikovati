// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for `#4255` (F08: Diagnostic Shading & Curvature Evaluation)
//! against the real native `oblikovati` desktop window.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    METHOD_BODY_FACE_EVALUATE, METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD,
    METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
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
fn live_surfacing_f08_diagnostic_shading_and_sphere_curvature() {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");

    call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "LiveF08Diagnostics" }),
    );
    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfacePrimitive",
            "args": { "name": "LiveSphere", "primitive": "sphere", "radius": 4.0 }
        }),
    );

    for (mode, active) in [
        ("zebra", true),
        ("gaussianCurvature", true),
        ("draft", true),
        ("off", false),
    ] {
        let reply = call(
            &proc,
            METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
            json!({ "mode": mode, "stripeCount": 14 }),
        );
        assert_eq!(reply["mode"], mode);
        assert_eq!(reply["active"], active);
    }

    let curv = call(
        &proc,
        METHOD_BODY_FACE_EVALUATE,
        json!({ "bodyIndex": 0, "faceIndex": 0, "mode": "curvature" }),
    );
    let gaussian = curv["curvature"][0]["gaussian"].as_f64().expect("gaussian");
    let mean = curv["curvature"][0]["mean"].as_f64().expect("mean");
    assert!((gaussian - 0.0625).abs() < 1e-2, "K={gaussian}");
    assert!((mean.abs() - 0.25).abs() < 1e-2, "H={mean}");
}
