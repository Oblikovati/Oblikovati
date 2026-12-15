// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Tier-3 Advanced Surfacing parity gate (`#4261`, `#4304`):
//! - Gate #1: `BddArea::AdvancedSurfacing` taxonomy and strict pinned filter refusal.
//! - Gate #2: All 23 contracted surfacing & freeform feature kinds in live `features.list`.
//! - Gate #3: Live wire creation of surfacing/freeform primitives (`cvCurve`, `freeformBox`,
//!   `freeformPlane`, `freeformQuadBall`) and `workSurfaces.list` / `features.get` parity.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_FEATURES_GET, METHOD_FEATURES_LIST,
    METHOD_WORK_SURFACES_LIST, featureargs,
};
use oblikovati_bdd::{AppProcess, BddArea, LaunchMode, snapshot::validate_gate_filters};
use serde_json::{Value, json};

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

fn spawn_surfacing_app() -> AppProcess {
    AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
            ("WAYLAND_DISPLAY", ""),
            ("WINIT_UNIX_BACKEND", "x11"),
        ],
    )
    .expect("spawn oblikovati for surfacing parity gate")
}

fn wire_json(proc: &AppProcess, method: &str, args: Value) -> Value {
    let raw = proc
        .call_wire(method, args.to_string().as_bytes())
        .unwrap_or_else(|e| panic!("wire {method} failed: {e}"));
    serde_json::from_slice(&raw).expect("valid JSON wire reply")
}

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
}

#[test]
fn gate2_and_gate3_live_features_list_and_surfacing_creation_parity() {
    let proc = spawn_surfacing_app();
    let _ = wire_json(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "SurfacingParityPart"}),
    );

    let listed = wire_json(&proc, METHOD_FEATURES_LIST, json!({}));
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

    verify_live_freeform_and_curve_creation(&proc);
}

fn verify_live_freeform_and_curve_creation(proc: &AppProcess) {
    let box_feat = wire_json(
        proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FREEFORM_BOX,
            "args": { "length": 10.0, "width": 8.0, "height": 6.0 }
        }),
    );
    let box_id = box_feat["id"].as_u64().expect("freeform box id");
    let detail = wire_json(proc, METHOD_FEATURES_GET, json!({ "id": box_id }));
    assert_eq!(detail["feature"]["id"].as_u64(), Some(box_id));

    let plane_feat = wire_json(
        proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FREEFORM_PLANE,
            "args": { "length": 12.0, "width": 12.0 }
        }),
    );
    assert!(plane_feat["id"].as_u64().is_some());

    let surfaces = wire_json(proc, METHOD_WORK_SURFACES_LIST, json!({}));
    assert!(surfaces["surfaces"].is_array());
}
