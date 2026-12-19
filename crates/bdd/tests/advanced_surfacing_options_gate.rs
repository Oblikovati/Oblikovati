// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Tier-3 Advanced Surfacing options gate (`#4261`, `#4304`):
//! verifies option-to-geometry deltas across multiple surfacing/freeform/curve tools
//! (`FreeformQuadBall`, `FreeformBox`, `FreeformPlane`, `CvCurve`), `analysis.measure`,
//! `inspect.setDiagnosticShading` modes, and live declarative diagnostic panel UI captures.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

mod common;

use common::surfacing_gate_helpers::{
    capture_gate_window, count_differing_pixels, create_part_document, spawn_surfacing_gate_app,
    wire_json,
};
use oblikovati_api::wire::{
    METHOD_ANALYSIS_MEASURE, METHOD_BODY_LIST, METHOD_BODY_PHYSICAL_PROPS, METHOD_COMMANDS_EXECUTE,
    METHOD_FEATURES_ADD, METHOD_FEATURES_GET, METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
    METHOD_MODEL_REFERENCE_KEYS, featureargs,
};
use oblikovati_bdd::AppProcess;
use serde_json::json;

#[test]
fn surfacing_freeform_curve_and_diagnostic_options_are_live_and_distinct() {
    let proc = spawn_surfacing_gate_app();
    create_part_document(&proc, "SurfacingOptionsPart");
    verify_distinct_quad_ball_options(&proc);
    create_part_document(&proc, "BoxOptionsPart");
    verify_distinct_freeform_box_options(&proc);
    verify_distinct_freeform_plane_areas(&proc);
    verify_distinct_cv_curve_lengths(&proc);
    verify_diagnostic_shading_and_panel_capture(&proc);
}

fn verify_distinct_quad_ball_options(proc: &AppProcess) {
    let small_id = add_quad_ball(proc, "2.5 cm");
    let small_vol = latest_body_volume_mm3(proc);
    let large_id = add_quad_ball(proc, "8.0 cm");
    let large_vol = latest_body_volume_mm3(proc);
    assert_ne!(small_id, large_id);
    assert_feature_kind_and_name(proc, small_id, "freeform", "FreeformQuadBall1");
    assert_feature_kind_and_name(proc, large_id, "freeform", "FreeformQuadBall2");
    assert!(
        large_vol > small_vol * 10.0,
        "8.0 cm ball volume ({large_vol} mm³) must greatly exceed 2.5 cm ball ({small_vol} mm³)"
    );
}

fn verify_distinct_freeform_box_options(proc: &AppProcess) {
    let compact_id = add_freeform_box(proc, ["2.0 cm", "2.0 cm", "2.0 cm"]);
    let compact_vol = latest_body_volume_mm3(proc);
    let wide_id = add_freeform_box(proc, ["6.0 cm", "5.0 cm", "4.0 cm"]);
    let wide_vol = latest_body_volume_mm3(proc);
    assert_ne!(compact_id, wide_id);
    assert!(
        wide_vol > compact_vol * 8.0,
        "6x5x4 cm freeform box ({wide_vol} mm³) must exceed 2x2x2 cm box ({compact_vol} mm³)"
    );
}

fn verify_distinct_freeform_plane_areas(proc: &AppProcess) {
    add_freeform_plane(proc, "3.0 cm", "2.0 cm");
    let small_area = measure_latest_body(proc, "area");
    add_freeform_plane(proc, "10.0 cm", "8.0 cm");
    let large_area = measure_latest_body(proc, "area");
    assert!(
        large_area > small_area * 10.0,
        "10x8 cm plane area ({large_area} mm²) must exceed 3x2 cm plane ({small_area} mm²)"
    );
}

fn add_freeform_plane(proc: &AppProcess, sx: &str, sy: &str) {
    let _ = wire_json(
        proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FREEFORM_PLANE,
            "args": { "sizeX": sx, "sizeY": sy }
        }),
    );
}

fn verify_distinct_cv_curve_lengths(proc: &AppProcess) {
    add_straight_cv_curve(proc, 2.0);
    let short_len = measure_latest_body_edge_length(proc);
    add_straight_cv_curve(proc, 12.0);
    let long_len = measure_latest_body_edge_length(proc);
    assert!(
        long_len > short_len * 4.0,
        "12 cm CV curve ({long_len} mm) must exceed 2 cm CV curve ({short_len} mm)"
    );
}

fn add_quad_ball(proc: &AppProcess, radius: &str) -> u64 {
    let reply = wire_json(
        proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FREEFORM_QUAD_BALL,
            "args": { "radius": radius }
        }),
    );
    reply["id"].as_u64().expect("quad ball feature id")
}

fn add_freeform_box(proc: &AppProcess, [sx, sy, sz]: [&str; 3]) -> u64 {
    let reply = wire_json(
        proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FREEFORM_BOX,
            "args": { "sizeX": sx, "sizeY": sy, "sizeZ": sz }
        }),
    );
    reply["id"].as_u64().expect("freeform box feature id")
}

fn add_straight_cv_curve(proc: &AppProcess, span_cm: f64) {
    let pts = json!([
        [0.0, 0.0, 0.0],
        [span_cm / 3.0, 0.0, 0.0],
        [2.0 * span_cm / 3.0, 0.0, 0.0],
        [span_cm, 0.0, 0.0]
    ]);
    let _ = wire_json(
        proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_CV_CURVE,
            "args": { "degree": 3, "points": pts }
        }),
    );
}

fn assert_feature_kind_and_name(proc: &AppProcess, id: u64, kind: &str, name: &str) {
    let detail = wire_json(proc, METHOD_FEATURES_GET, json!({ "id": id }));
    assert_eq!(detail["feature"]["kind"].as_str(), Some(kind));
    assert_eq!(detail["feature"]["name"].as_str(), Some(name));
}

fn latest_body_index(proc: &AppProcess) -> i64 {
    let list = wire_json(proc, METHOD_BODY_LIST, json!({}));
    let count = list["bodies"].as_array().expect("bodies array").len();
    assert!(count > 0, "expected at least one evaluated body");
    (count - 1) as i64
}

fn latest_body_volume_mm3(proc: &AppProcess) -> f64 {
    let body_index = latest_body_index(proc);
    let props = wire_json(
        proc,
        METHOD_BODY_PHYSICAL_PROPS,
        json!({ "bodyIndex": body_index }),
    );
    let vol = props["volumeMm3"].as_f64().expect("evaluated volumeMm3");
    assert!(
        vol.is_finite() && vol > 0.0,
        "expected positive volume, got {vol}"
    );
    vol
}

fn measure_latest_body(proc: &AppProcess, measure_type: &str) -> f64 {
    let body_index = latest_body_index(proc);
    let res = wire_json(
        proc,
        METHOD_ANALYSIS_MEASURE,
        json!({ "bodyIndex": body_index, "type": measure_type }),
    );
    let val = res["value"].as_f64().expect("measured scalar value");
    assert!(
        val.is_finite() && val > 0.0,
        "expected positive {measure_type}, got {val}"
    );
    val
}

fn measure_latest_body_edge_length(proc: &AppProcess) -> f64 {
    let body_index = latest_body_index(proc);
    let refs = wire_json(proc, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let edge_key = refs["bodies"][body_index as usize]["edges"][0]["key"]
        .as_str()
        .expect("latest body edge reference key");
    let res = wire_json(
        proc,
        METHOD_ANALYSIS_MEASURE,
        json!({ "bodyIndex": body_index, "type": "length", "keyA": edge_key }),
    );
    let val = res["value"].as_f64().expect("measured length value");
    assert!(
        val.is_finite() && val > 0.0,
        "expected positive length, got {val}"
    );
    val
}

fn verify_diagnostic_shading_and_panel_capture(proc: &AppProcess) {
    cycle_diagnostic_shading_modes(proc);
    let tmp = tempfile::tempdir().expect("options capture tempdir");
    let _ = wire_json(proc, METHOD_COMMANDS_EXECUTE, json!({ "id": "Cancel" }));
    let closed_img = capture_gate_window(proc, tmp.path(), "01_closed");
    let _ = wire_json(
        proc,
        METHOD_COMMANDS_EXECUTE,
        json!({ "id": "Surface.ZebraAnalysis" }),
    );
    let zebra_img = capture_gate_window(proc, tmp.path(), "02_zebra_panel");
    assert!(
        count_differing_pixels(&closed_img, &zebra_img) > 500,
        "Zebra Analysis declarative Properties panel must visibly render in live window capture"
    );
}

fn cycle_diagnostic_shading_modes(proc: &AppProcess) {
    for mode in ["zebra", "gaussianCurvature", "isophotes", "draft", "off"] {
        let reply = wire_json(
            proc,
            METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
            json!({ "mode": mode }),
        );
        assert_eq!(reply["mode"].as_str(), Some(mode));
    }
}
