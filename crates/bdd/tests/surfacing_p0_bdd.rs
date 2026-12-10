// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for Tier P0 Advanced Surfacing (`#4248` F01 & `#4249` F02)
//! against the real native `oblikovati` desktop window: construction work planes + `flipNormal`,
//! work points/axes, studio camera `view.{get,set}Camera`, `skin` NURBS surface, `workSurfaces.*`,
//! Work-Plane-bound `symmetry.{get,set,realize}` (associative Mirror + Stitch), `cvSculpt`,
//! undo/redo, `.opd` persistence, live `viewport.captureWindow` PNG, native X11 input provenance,
//! and `BddRunReport` output.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    types::{WORK_AXIS_LINE, WORK_PLANE_OFFSET},
    wire::{
        CaptureWindowArgs, METHOD_BODY_LIST, METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_OPEN,
        METHOD_DOCUMENTS_SAVE_AS, METHOD_FEATURES_ADD, METHOD_SYMMETRY_GET,
        METHOD_SYMMETRY_REALIZE, METHOD_SYMMETRY_SET, METHOD_TRANSACTION_REDO,
        METHOD_TRANSACTION_UNDO, METHOD_VIEW_GET_CAMERA, METHOD_VIEW_SET_CAMERA,
        METHOD_WORK_AXES_CREATE, METHOD_WORK_PLANES_CREATE, METHOD_WORK_PLANES_FLIP_NORMAL,
        METHOD_WORK_PLANES_LIST, METHOD_WORK_POINTS_CREATE, METHOD_WORK_SURFACES_GET,
        METHOD_WORK_SURFACES_LIST, METHOD_WORK_SURFACES_RENAME, METHOD_WORK_SURFACES_SET_VISIBLE,
    },
};
use oblikovati_bdd::{
    AppProcess, BddArea, BddRunReport, InputProvenanceLedger, LaunchMode,
    resolve_oblikovati_binary, write_bdd_run_report,
};
use serde_json::{Value, json};
use std::path::Path;
use tempfile::TempDir;

fn call(proc: &AppProcess, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode payload");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|err| panic!("live {method} failed: {err}"));
    serde_json::from_slice(&reply).expect("decode reply")
}

fn line_curve(a: [f64; 3], b: [f64; 3]) -> Value {
    json!({
        "degree": 1,
        "knots": [0.0, 0.0, 1.0, 1.0],
        "controlPoints": [a, b],
        "weights": [1.0, 1.0]
    })
}

fn planar_patch_json() -> Value {
    json!({
        "uDegree": 1,
        "vDegree": 1,
        "uKnots": [0.0, 0.0, 1.0, 1.0],
        "vKnots": [0.0, 0.0, 1.0, 1.0],
        "cvGrid": [
            [[0.0, 0.0, 0.0], [0.0, 4.0, 0.0]],
            [[6.0, 0.0, 0.0], [6.0, 4.0, 0.0]]
        ]
    })
}

#[test]
fn live_surfacing_p0_f01_f02_datums_symmetry_cv_sculpt_reopen_and_png() {
    let dir = TempDir::new().expect("tempdir");
    let part_path = dir.path().join("half-hood-live.opd");
    let png_path = dir.path().join("half-hood-live.png");

    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
            ("WAYLAND_DISPLAY", ""),
            ("WINIT_UNIX_BACKEND", "x11"),
        ],
    )
    .expect("spawn oblikovati");

    let doc = call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "LiveHalfHood" }),
    );
    let doc_id = doc["id"].as_u64().expect("part doc id");

    // F01 (#4248): Construction work plane + flip normal + work point + work axis + studio camera.
    let wp = call(
        &proc,
        METHOD_WORK_PLANES_CREATE,
        json!({ "kind": WORK_PLANE_OFFSET.0, "refs": ["origin/plane/xz"], "offset": "20 mm" }),
    );
    let wp_idx = wp["index"].as_i64().unwrap();
    let planes_before = call(&proc, METHOD_WORK_PLANES_LIST, json!({}))["planes"]
        .as_array()
        .unwrap()
        .clone();
    let n_before = planes_before
        .iter()
        .find(|p| p["index"] == wp_idx)
        .expect("created work plane")["normal"]
        .as_array()
        .unwrap()
        .clone();
    let flipped = call(
        &proc,
        METHOD_WORK_PLANES_FLIP_NORMAL,
        json!({ "index": wp_idx }),
    );
    let n_after = flipped["plane"]["normal"].as_array().unwrap();
    let dot: f64 = n_before
        .iter()
        .zip(n_after.iter())
        .map(|(a, b)| a.as_f64().unwrap() * b.as_f64().unwrap())
        .sum();
    assert!(dot < -0.99, "work plane normal did not flip: dot={dot}");

    call(
        &proc,
        METHOD_WORK_POINTS_CREATE,
        json!({ "kind": "position", "at": [1.0, 2.0, 3.0] }),
    );
    call(
        &proc,
        METHOD_WORK_AXES_CREATE,
        json!({ "kind": WORK_AXIS_LINE.0, "origin": [0.0, 0.0, 0.0], "direction": [0.0, 0.0, 1.0] }),
    );
    call(
        &proc,
        METHOD_VIEW_SET_CAMERA,
        json!({
            "document": doc_id,
            "eye": [18.0, 14.0, 12.0],
            "target": [3.0, 0.0, 0.5],
            "up": [0.0, 0.0, 1.0],
            "fov": 0.785
        }),
    );
    let cam = call(&proc, METHOD_VIEW_GET_CAMERA, json!({ "document": doc_id }));
    assert!((cam["eye"][0].as_f64().unwrap() - 18.0).abs() < 1e-3);

    // F02 (#4249): Author half-hood Skin NURBS surface, workSurface ops, XZ symmetry + realize, CV sculpt.
    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "skin",
            "args": {
                "name": "HalfHoodSkin",
                "sections": [
                    line_curve([0.0, 0.0, 0.0], [6.0, 0.0, 0.0]),
                    line_curve([0.0, 4.0, 0.5], [6.0, 4.0, 0.5])
                ]
            }
        }),
    );
    let surfaces = call(&proc, METHOD_WORK_SURFACES_LIST, json!({}))["surfaces"]
        .as_array()
        .unwrap()
        .clone();
    assert!(!surfaces.is_empty());
    let srf_idx = surfaces[0]["index"].as_i64().unwrap();
    let srf_key = call(&proc, METHOD_BODY_LIST, json!({}))["bodies"][0]["key"]
        .as_str()
        .unwrap()
        .to_owned();
    call(
        &proc,
        METHOD_WORK_SURFACES_RENAME,
        json!({ "index": srf_idx, "name": "HalfHoodOuter" }),
    );
    call(
        &proc,
        METHOD_WORK_SURFACES_SET_VISIBLE,
        json!({ "index": srf_idx, "visible": true }),
    );
    let got_srf = call(&proc, METHOD_WORK_SURFACES_GET, json!({ "index": srf_idx }));
    assert_eq!(got_srf["surface"]["name"], "HalfHoodOuter");

    call(
        &proc,
        METHOD_SYMMETRY_SET,
        json!({
            "enabled": true,
            "workPlaneRef": "origin/plane/xz",
            "targetBodyKeys": [srf_key],
            "centerlineContinuity": "g1",
            "showZebra": true
        }),
    );
    assert_eq!(call(&proc, METHOD_SYMMETRY_GET, json!({}))["enabled"], true);
    let realized = call(
        &proc,
        METHOD_SYMMETRY_REALIZE,
        json!({ "stitch": true, "stitchTolerance": "0.1 mm", "name": "HoodMirror" }),
    );
    assert_eq!(realized["mirrorFeature"]["name"], "HoodMirror");
    assert!(realized["stitchFeature"].is_object());

    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "cvSculpt",
            "args": {
                "name": "CrownPull",
                "baseSurface": planar_patch_json(),
                "offsets": [{ "uIndex": 1, "vIndex": 1, "deltaUvn": [0.0, 0.0, 1.5] }]
            }
        }),
    );

    let count_after = call(&proc, METHOD_BODY_LIST, json!({}))["bodies"]
        .as_array()
        .unwrap()
        .len();
    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(
        call(&proc, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len()
            + 1,
        count_after
    );
    call(&proc, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&proc, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        count_after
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
        call(&proc, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        count_after
    );

    let capture = proc
        .client()
        .view()
        .capture_window(&CaptureWindowArgs {
            path: png_path.to_str().unwrap().into(),
        })
        .expect("viewport.captureWindow");
    assert!(capture.width > 0 && capture.height > 0);
    assert!(
        std::fs::read(&png_path)
            .unwrap()
            .starts_with(b"\x89PNG\r\n\x1a\n")
    );

    let mut ledger = InputProvenanceLedger::new(true);
    #[cfg(target_os = "linux")]
    {
        let win = proc.wait_for_os_window(150).expect("mapped X11 window");
        oblikovati_bdd::NativeOsInput::x11_click(&mut ledger, win.center()).expect("x11_click");
        oblikovati_bdd::NativeOsInput::x11_key_tap(&mut ledger, oblikovati_bdd::KEYSYM_ESCAPE)
            .expect("x11_key_tap");
        ledger.verify_acceptance().expect("acceptance provenance");
    }

    let bin = resolve_oblikovati_binary().expect("oblikovati binary");
    let report = BddRunReport::new(
        BddArea::SolidModel,
        Path::new("features/advanced-surfacing/construction-plane/construction-plane.feature"),
        None,
        1,
        0,
        0,
        0,
        &bin,
        ledger.entries().to_vec(),
    );
    assert!(write_bdd_run_report(dir.path(), &report).unwrap().is_file());
}
