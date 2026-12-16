// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Tier-3 Advanced Surfacing parity gate (`#4261`, `#4304`):
//! - Gate #1: `BddArea::AdvancedSurfacing` taxonomy, 7-area snapshot discovery, and strict filter refusal.
//! - Gate #2: All 24 contracted surfacing & freeform feature kinds in live `features.list`.
//! - Gate #3: Live multi-tool surfacing/freeform creation, real `freeform.*` cage mutations &
//!   SubD-to-NURBS conversion, declarative surfacing UI panel activation, and live window capture.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

mod common;

use common::surfacing_gate_helpers::{
    capture_gate_window, count_differing_pixels, create_part_document, spawn_surfacing_gate_app,
    wire_json,
};
use oblikovati_api::wire::{
    METHOD_COMMANDS_EXECUTE, METHOD_FEATURES_ADD, METHOD_FEATURES_GET, METHOD_FEATURES_LIST,
    METHOD_FREEFORM_CONVERT_TO_NURBS, METHOD_FREEFORM_CREASE_EDGES, METHOD_FREEFORM_GET_CAGE,
    METHOD_FREEFORM_MOVE_VERTICES, METHOD_FREEFORM_SET_LEVEL, METHOD_WORK_SURFACES_LIST,
    featureargs,
};
use oblikovati_bdd::{
    AppProcess, BddArea, discover_features, resolve_feature_path,
    snapshot::{resolve_root_with, validate_gate_filters},
};
use serde_json::json;

const CONTRACTED_SURFACING_KINDS: &[&str] = &[
    featureargs::KIND_BOUNDARY_PATCH,
    featureargs::KIND_RULED_SURFACE,
    featureargs::KIND_NETWORK_SURFACE,
    featureargs::KIND_FILL_SURFACE,
    featureargs::KIND_FIT_SURFACE,
    featureargs::KIND_BRIDGE_SURFACE,
    featureargs::KIND_SURFACE_OFFSET,
    featureargs::KIND_SURFACE_FILLET,
    featureargs::KIND_TRIM,
    featureargs::KIND_EXTEND,
    featureargs::KIND_ALIGN_SURFACE,
    featureargs::KIND_REBUILD_SURFACE,
    featureargs::KIND_FAIR_SURFACE,
    featureargs::KIND_CV_CURVE,
    featureargs::KIND_EDIT_POINT_CURVE,
    featureargs::KIND_BLEND_CURVE,
    featureargs::KIND_CV_SCULPT,
    featureargs::KIND_DEFORM,
    featureargs::KIND_FREEFORM_BOX,
    featureargs::KIND_FREEFORM_PLANE,
    featureargs::KIND_FREEFORM_QUAD_BALL,
    featureargs::KIND_CONVERT_TO_BASE_FEATURE,
    featureargs::KIND_MESH,
    featureargs::KIND_STITCH,
];

#[test]
fn gate1_advanced_surfacing_area_is_registered_and_strict_filters_refuse() {
    assert!(BddArea::ALL.contains(&BddArea::AdvancedSurfacing));
    assert_eq!(
        BddArea::parse("advanced-surfacing").unwrap(),
        BddArea::AdvancedSurfacing
    );
    assert_eq!(BddArea::AdvancedSurfacing.as_str(), "advanced-surfacing");
    assert!(!BddArea::AdvancedSurfacing.ported_scenarios().is_empty());
    assert!(validate_gate_filters(true, &["OBK_BDD_FEATURE"]).is_err());
    assert!(validate_gate_filters(true, &[]).is_ok());
    let checkout = resolve_root_with(None, true).expect("restore 7-area snapshot");
    let surf_dir = resolve_feature_path(&checkout, BddArea::AdvancedSurfacing, None);
    let features = discover_features(&surf_dir).expect("discover surfacing features");
    assert!(
        features.len() >= 100,
        "expected >= 100 surfacing .feature files"
    );
}

#[test]
fn gate2_and_gate3_live_features_list_surfacing_tools_freeform_cage_and_ui_capture() {
    let proc = spawn_surfacing_gate_app();
    create_part_document(&proc, "SurfacingParityPart");
    verify_contracted_feature_kinds(&proc);
    verify_live_freeform_cage_mutations_and_nurbs(&proc);
    verify_live_curves_and_work_surfaces(&proc);
    verify_live_surfacing_ui_panels_and_capture(&proc);
}

fn verify_contracted_feature_kinds(proc: &AppProcess) {
    let listed = wire_json(proc, METHOD_FEATURES_LIST, json!({}));
    let kinds: Vec<&str> = listed["kinds"]
        .as_array()
        .expect("kinds array")
        .iter()
        .filter_map(|item| item["kind"].as_str())
        .collect();
    for expected in CONTRACTED_SURFACING_KINDS {
        assert!(
            kinds.contains(expected),
            "live features.list missing contracted kind {expected:?}"
        );
    }
}

fn verify_live_freeform_cage_mutations_and_nurbs(proc: &AppProcess) {
    let box_feat = wire_json(
        proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FREEFORM_BOX,
            "args": { "sizeX": "10 cm", "sizeY": "8 cm", "sizeZ": "6 cm" }
        }),
    );
    let box_id = box_feat["id"].as_u64().expect("freeform box id");
    let detail = wire_json(proc, METHOD_FEATURES_GET, json!({ "id": box_id }));
    assert_eq!(detail["feature"]["id"].as_u64(), Some(box_id));
    let cage0 = wire_json(proc, METHOD_FREEFORM_GET_CAGE, json!({ "id": box_id }));
    let v0_x = cage0["vertices"][0][0].as_f64().expect("initial v0.x");
    assert!(cage0["faces"].as_array().expect("cage faces").len() >= 6);
    mutate_and_verify_cage(proc, box_id, v0_x);
    convert_and_verify_nurbs(proc, box_id);
}

fn mutate_and_verify_cage(proc: &AppProcess, box_id: u64, v0_x: f64) {
    let _ = wire_json(
        proc,
        METHOD_FREEFORM_SET_LEVEL,
        json!({ "id": box_id, "level": 2 }),
    );
    let _ = wire_json(
        proc,
        METHOD_FREEFORM_MOVE_VERTICES,
        json!({ "id": box_id, "vertices": [0, 1], "translation": [1.5, 0.0, 2.0] }),
    );
    let _ = wire_json(
        proc,
        METHOD_FREEFORM_CREASE_EDGES,
        json!({ "id": box_id, "edges": [[0, 1]], "sharpness": 0.75 }),
    );
    let cage1 = wire_json(proc, METHOD_FREEFORM_GET_CAGE, json!({ "id": box_id }));
    assert_eq!(cage1["level"].as_i64(), Some(2));
    let next_x = cage1["vertices"][0][0].as_f64().expect("moved v0.x");
    assert!((next_x - (v0_x + 1.5)).abs() < 1.0e-6);
    assert_eq!(cage1["creasedEdges"][0]["sharpness"].as_f64(), Some(0.75));
}

fn convert_and_verify_nurbs(proc: &AppProcess, box_id: u64) {
    let conv = wire_json(
        proc,
        METHOD_FREEFORM_CONVERT_TO_NURBS,
        json!({ "id": box_id, "replace": false, "name": "ConvertedSubdNurbs" }),
    );
    assert_eq!(conv["feature"]["name"].as_str(), Some("ConvertedSubdNurbs"));
    let body_key = conv["outputs"]["bodyKey"].as_str().unwrap_or_default();
    assert!(!body_key.is_empty(), "expected NURBS surface bodyKey");
}

fn verify_live_curves_and_work_surfaces(proc: &AppProcess) {
    let plane_feat = wire_json(
        proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FREEFORM_PLANE,
            "args": { "sizeX": "12 cm", "sizeY": "12 cm" }
        }),
    );
    assert!(plane_feat["id"].as_u64().is_some());
    add_arched_cv_curve(proc);
    let surfaces = wire_json(proc, METHOD_WORK_SURFACES_LIST, json!({}));
    let list = surfaces["surfaces"].as_array().expect("work surfaces");
    assert!(list.len() >= 2);
}

fn add_arched_cv_curve(proc: &AppProcess) {
    let pts = json!([
        [0.0, 0.0, 0.0],
        [4.0, 2.0, 1.0],
        [8.0, 2.0, 1.0],
        [12.0, 0.0, 0.0]
    ]);
    let cv = wire_json(
        proc,
        METHOD_FEATURES_ADD,
        json!({ "kind": featureargs::KIND_CV_CURVE, "args": { "degree": 3, "points": pts } }),
    );
    assert!(cv["id"].as_u64().is_some());
}

fn verify_live_surfacing_ui_panels_and_capture(proc: &AppProcess) {
    let tmp = tempfile::tempdir().expect("capture tempdir");
    let _ = wire_json(proc, METHOD_COMMANDS_EXECUTE, json!({ "id": "Cancel" }));
    let base_img = capture_gate_window(proc, tmp.path(), "01_base_part");
    for cmd in [
        "Surface.Ruled",
        "Surface.Trim",
        "Surface.Stitch",
        "Freeform.Box",
    ] {
        let reply = wire_json(proc, METHOD_COMMANDS_EXECUTE, json!({ "id": cmd }));
        assert_eq!(reply["ok"].as_bool(), Some(true), "commands.execute({cmd})");
    }
    let panel_img = capture_gate_window(proc, tmp.path(), "02_freeform_panel");
    assert!(
        count_differing_pixels(&base_img, &panel_img) > 500,
        "docked Surfacing/Freeform Properties panel must visibly render in live window capture"
    );
}
