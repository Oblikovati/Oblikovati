// SPDX-License-Identifier: GPL-2.0-only
//! Wave 3 (`#4303`) live black-box desktop acceptance test exercising the full 3D Sketch
//! workflow through the real native `oblikovati` window over public `oblikovati-api` wire
//! calls (`sketch3d.*`), native Vulkan capture, undo/redo, `.opd` save/reopen, and `BddRunReport`.
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::{
    CaptureViewportArgs, METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_OPEN, METHOD_DOCUMENTS_SAVE_AS,
    METHOD_SKETCH3_D_ADD_CONSTRAINT, METHOD_SKETCH3_D_ADD_DIMENSION, METHOD_SKETCH3_D_ADD_ENTITY,
    METHOD_SKETCH3_D_CONSTRAINT_STATUS, METHOD_SKETCH3_D_CONSTRAINTS, METHOD_SKETCH3_D_CREATE,
    METHOD_SKETCH3_D_DIMENSIONS, METHOD_SKETCH3_D_DRIVE_DIMENSION, METHOD_SKETCH3_D_EDIT,
    METHOD_SKETCH3_D_ENTITIES, METHOD_SKETCH3_D_EXIT_EDIT, METHOD_SKETCH3_D_GET,
    METHOD_SKETCH3_D_LIST, METHOD_SKETCH3_D_PATHS, METHOD_SKETCH3_D_REFERENCE_KEY,
    METHOD_SKETCH3_D_SET_PROPERTY, METHOD_SKETCH3_D_SOLVE, METHOD_SKETCH3_D_TRANSFORM,
    METHOD_TRANSACTION_REDO, METHOD_TRANSACTION_UNDO,
};
use oblikovati_bdd::{
    AppProcess, BddArea, BddRunReport, LaunchMode, resolve_oblikovati_binary, write_bdd_run_report,
};
use serde_json::{Value, json};
use std::path::Path;
use tempfile::TempDir;

fn call(proc: &AppProcess, method: &str, body: Value) -> Value {
    let raw = serde_json::to_vec(&body).expect("encode wire args");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|e| panic!("live wire call {method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode wire json")
}

fn verify_vulkan_capture(proc: &AppProcess, png_path: &Path) {
    proc.client()
        .view()
        .capture(&CaptureViewportArgs {
            path: png_path.to_string_lossy().into_owned(),
        })
        .expect("live Vulkan viewport.capture");
    let file = std::fs::File::open(png_path).expect("open captured PNG");
    let mut reader = png::Decoder::new(file).read_info().expect("decode PNG");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("PNG frame");
    assert!(info.width >= 64 && info.height >= 64);
}

#[test]
fn wave3_sketch3d_live_workflow_save_reopen_and_capture() {
    let tmp = TempDir::new().expect("tempdir");
    let mut proc = AppProcess::spawn(LaunchMode::from_env(), &[]).expect("spawn live oblikovati");
    #[cfg(target_os = "linux")]
    if LaunchMode::from_env() == LaunchMode::LiveWindowTcp {
        let win = proc.wait_for_os_window(150).expect("live OS window");
        assert!(!win.title.is_empty());
    }

    let doc_id = call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "Wave3Sketch3dPart" }),
    )["id"]
        .as_u64()
        .expect("part doc id");
    let idx = call(
        &proc,
        METHOD_SKETCH3_D_CREATE,
        json!({ "name": "Wave3Spatial" }),
    )["sketchIndex"]
        .as_i64()
        .expect("sketchIndex");

    call(&proc, METHOD_SKETCH3_D_EDIT, json!({ "sketchIndex": idx }));
    let l1 = call(
        &proc,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": idx,
            "kind": "line",
            "points": [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0]],
        }),
    )["entityId"]
        .as_u64()
        .expect("line1 id");
    let l2 = call(
        &proc,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": idx,
            "kind": "line",
            "points": [[5.0, 0.0, 0.0], [5.0, 4.0, 2.0]],
        }),
    )["entityId"]
        .as_u64()
        .expect("line2 id");
    call(
        &proc,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": idx,
            "kind": "spline",
            "points": [[0.0, 0.0, 0.0], [2.0, 2.0, 1.0], [4.0, 1.0, 3.0]],
        }),
    );

    call(
        &proc,
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        json!({
            "sketchIndex": idx,
            "kind": oblikovati_api::types::GEO3_D_PARALLEL_TO_X_AXIS.0.as_ref(),
            "entities": [l1],
        }),
    );
    let dim_idx = call(
        &proc,
        METHOD_SKETCH3_D_ADD_DIMENSION,
        json!({ "sketchIndex": idx, "kind": "lineLength", "entities": [l1], "expression": "50 mm" }),
    )["index"]
        .as_i64()
        .expect("dim idx");
    call(
        &proc,
        METHOD_SKETCH3_D_DRIVE_DIMENSION,
        json!({ "sketchIndex": idx, "dimensionIndex": dim_idx, "expression": "60 mm" }),
    );
    call(
        &proc,
        METHOD_SKETCH3_D_TRANSFORM,
        json!({ "sketchIndex": idx, "op": "copy", "entities": [l2], "vector": [0.0, 2.0, 0.0] }),
    );
    call(
        &proc,
        METHOD_SKETCH3_D_SET_PROPERTY,
        json!({ "sketchIndex": idx, "property": "visible", "value": "true" }),
    );
    call(&proc, METHOD_SKETCH3_D_SOLVE, json!({ "sketchIndex": idx }));
    call(
        &proc,
        METHOD_SKETCH3_D_CONSTRAINT_STATUS,
        json!({ "sketchIndex": idx }),
    );
    assert!(
        call(
            &proc,
            METHOD_SKETCH3_D_ENTITIES,
            json!({ "sketchIndex": idx })
        )["entities"]
            .as_array()
            .is_some_and(|a| a.len() >= 3)
    );
    assert!(
        call(
            &proc,
            METHOD_SKETCH3_D_CONSTRAINTS,
            json!({ "sketchIndex": idx })
        )["constraints"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    );
    assert!(
        call(
            &proc,
            METHOD_SKETCH3_D_DIMENSIONS,
            json!({ "sketchIndex": idx })
        )["dimensions"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    );
    call(&proc, METHOD_SKETCH3_D_PATHS, json!({ "sketchIndex": idx }));
    let rk = call(
        &proc,
        METHOD_SKETCH3_D_REFERENCE_KEY,
        json!({ "sketchIndex": idx }),
    );
    assert!(
        rk["referenceKey"]
            .as_str()
            .is_some_and(|s| s.contains("sketch3d"))
    );
    assert_eq!(
        call(&proc, METHOD_SKETCH3_D_GET, json!({ "sketchIndex": idx }))["name"].as_str(),
        Some("Wave3Spatial")
    );
    assert_eq!(
        call(&proc, METHOD_SKETCH3_D_LIST, json!({}))["sketches"]
            .as_array()
            .map_or(0, Vec::len),
        1
    );
    call(
        &proc,
        METHOD_SKETCH3_D_EXIT_EDIT,
        json!({ "sketchIndex": idx }),
    );

    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    call(&proc, METHOD_TRANSACTION_REDO, json!({}));

    let png_path = tmp.path().join("wave3-sketch3d-live.png");
    verify_vulkan_capture(&proc, &png_path);

    let part_path = tmp.path().join("Wave3Sketch3dPart.opd");
    call(
        &proc,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "document": doc_id, "newFullDocumentName": part_path.to_str().unwrap() }),
    );
    let reopened = call(
        &proc,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": part_path.to_str().unwrap() }),
    );
    assert!(reopened["id"].as_u64().is_some());

    let bin = resolve_oblikovati_binary().unwrap_or_default();
    let report = BddRunReport::new(
        BddArea::Sketch3d,
        &part_path,
        Some("Wave 3 Sketch3D live showcase"),
        39,
        0,
        0,
        0,
        &bin,
        Vec::new(),
    );
    let report_path = write_bdd_run_report(tmp.path(), &report).expect("write wave3 report");
    assert!(report_path.is_file());
    proc.shutdown();
}
