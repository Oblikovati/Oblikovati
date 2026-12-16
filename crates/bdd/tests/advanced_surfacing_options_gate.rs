// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Tier-3 Advanced Surfacing options gate (`#4261`, `#4304`):
//! verifies surfacing feature option parameters (`FreeformQuadBall` radii `2.5 cm` vs `8.0 cm`,
//! and `inspect.setDiagnosticShading` modes) persist and produce distinct evaluated geometry
//! deltas through the live black-box wire API.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

#[path = "common/surfacing_gate_helpers.rs"]
mod helpers;

use helpers::{create_part_document, spawn_surfacing_gate_app, wire_json};
use oblikovati_api::wire::{
    METHOD_BODY_PHYSICAL_PROPS, METHOD_FEATURES_ADD, METHOD_FEATURES_GET,
    METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, featureargs,
};
use oblikovati_bdd::AppProcess;
use serde_json::json;

#[test]
fn surfacing_freeform_and_diagnostic_options_are_live_and_distinct() {
    let proc = spawn_surfacing_gate_app();
    create_part_document(&proc, "SurfacingOptionsPart");
    verify_distinct_freeform_options(&proc);
    verify_diagnostic_shading_modes(&proc);
}

fn verify_distinct_freeform_options(proc: &AppProcess) {
    let small_id = add_quad_ball(proc, "2.5 cm", "SmallBall");
    let small_vol = body_volume_mm3(proc, 0);
    let large_id = add_quad_ball(proc, "8.0 cm", "LargeBall");
    let large_vol = body_volume_mm3(proc, 1);
    assert_ne!(small_id, large_id);
    assert_quad_ball_detail(proc, small_id, "SmallBall");
    assert_quad_ball_detail(proc, large_id, "LargeBall");
    assert!(
        large_vol > small_vol * 10.0,
        "8.0 cm ball volume ({large_vol} mm³) must greatly exceed 2.5 cm ball ({small_vol} mm³)"
    );
}

fn add_quad_ball(proc: &AppProcess, radius: &str, name: &str) -> u64 {
    let reply = wire_json(
        proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FREEFORM_QUAD_BALL,
            "args": { "radius": radius, "name": name }
        }),
    );
    reply["id"].as_u64().expect("quad ball feature id")
}

fn assert_quad_ball_detail(proc: &AppProcess, id: u64, expected_name: &str) {
    let detail = wire_json(proc, METHOD_FEATURES_GET, json!({ "id": id }));
    assert_eq!(detail["feature"]["kind"].as_str(), Some("freeform"));
    assert_eq!(detail["feature"]["name"].as_str(), Some(expected_name));
}

fn body_volume_mm3(proc: &AppProcess, body_index: i64) -> f64 {
    let props = wire_json(
        proc,
        METHOD_BODY_PHYSICAL_PROPS,
        json!({ "bodyIndex": body_index }),
    );
    let vol = props["volumeMm3"]
        .as_f64()
        .expect("evaluated volumeMm3 for freeform body");
    assert!(
        vol.is_finite() && vol > 0.0,
        "expected positive volume, got {vol}"
    );
    vol
}

fn verify_diagnostic_shading_modes(proc: &AppProcess) {
    for mode in ["zebra", "gaussianCurvature", "draft", "off"] {
        let reply = wire_json(
            proc,
            METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
            json!({ "mode": mode }),
        );
        assert_eq!(
            reply["mode"].as_str(),
            Some(mode),
            "inspect.setDiagnosticShading({mode}) must echo active mode"
        );
    }
}
