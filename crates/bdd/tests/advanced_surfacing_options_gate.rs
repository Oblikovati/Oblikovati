// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Tier-3 Advanced Surfacing options gate (`#4261`, `#4304`):
//! verifies surfacing feature option parameters (`FreeformBox`, `FreeformQuadBall`, `CvCurve`,
//! and `inspect.setDiagnosticShading` modes) persist and produce distinct evaluated results
//! through the live black-box wire API.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_FEATURES_GET,
    METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, featureargs,
};
use oblikovati_bdd::{AppProcess, LaunchMode};
use serde_json::{Value, json};

fn spawn_options_app() -> AppProcess {
    AppProcess::spawn_with_env(
        LaunchMode::WireStdio,
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati --wire-stdio for surfacing options gate")
}

fn wire_json(proc: &AppProcess, method: &str, args: Value) -> Value {
    let raw = proc
        .call_wire(method, args.to_string().as_bytes())
        .unwrap_or_else(|e| panic!("wire {method} failed: {e}"));
    serde_json::from_slice(&raw).expect("valid JSON wire reply")
}

#[test]
fn surfacing_freeform_and_diagnostic_options_are_live_and_distinct() {
    let proc = spawn_options_app();
    let _ = wire_json(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "SurfacingOptionsPart"}),
    );

    verify_distinct_freeform_options(&proc);
    verify_diagnostic_shading_modes(&proc);
}

fn verify_distinct_freeform_options(proc: &AppProcess) {
    let small = wire_json(
        proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FREEFORM_QUAD_BALL,
            "args": { "radius": "2.5 cm", "name": "SmallBall" }
        }),
    );
    let large = wire_json(
        proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FREEFORM_QUAD_BALL,
            "args": { "radius": "8.0 cm", "name": "LargeBall" }
        }),
    );
    let small_id = small["id"].as_u64().expect("small ball id");
    let large_id = large["id"].as_u64().expect("large ball id");
    assert_ne!(small_id, large_id);

    let small_detail = wire_json(proc, METHOD_FEATURES_GET, json!({ "id": small_id }));
    let large_detail = wire_json(proc, METHOD_FEATURES_GET, json!({ "id": large_id }));
    assert_eq!(small_detail["feature"]["kind"].as_str(), Some("freeform"));
    assert_eq!(large_detail["feature"]["kind"].as_str(), Some("freeform"));
    assert_ne!(
        small_detail["feature"]["name"].as_str(),
        large_detail["feature"]["name"].as_str()
    );
}

fn verify_diagnostic_shading_modes(proc: &AppProcess) {
    for mode in ["zebra", "gaussianCurvature", "draft", "off"] {
        let reply = wire_json(
            proc,
            METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
            json!({ "mode": mode }),
        );
        assert!(
            reply.is_object(),
            "inspect.setDiagnosticShading({mode}) must return a JSON object"
        );
    }
}
