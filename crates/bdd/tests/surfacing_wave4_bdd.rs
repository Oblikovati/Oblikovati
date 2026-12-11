// SPDX-License-Identifier: GPL-2.0-only
//! Wave 4 (`#4304`) live black-box desktop acceptance tests exercising Class-A Advanced
//! Surfacing (F01-F13) through the real native `oblikovati` window over public `oblikovati-api`
//! wire endpoints, native Vulkan framebuffer capture, undo/redo, `.opd` save/reopen, and the
//! `features/advanced-surfacing/integration.feature` Cucumber suite.
#![allow(unused_crate_dependencies)]

use cucumber::{World as _, WriterExt as _, writer, writer::Stats as _};
use oblikovati_api::{
    types::WORK_PLANE_OFFSET,
    wire::{
        CaptureViewportArgs, METHOD_COLLECTIONS_ASSIGN_BODIES, METHOD_COLLECTIONS_CREATE,
        METHOD_COLLECTIONS_LIST, METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_OPEN,
        METHOD_DOCUMENTS_SAVE_AS, METHOD_FEATURES_ADD, METHOD_FEATURES_LIST,
        METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, METHOD_SYMMETRY_GET, METHOD_SYMMETRY_REALIZE,
        METHOD_SYMMETRY_SET, METHOD_TRANSACTION_REDO, METHOD_TRANSACTION_UNDO,
        METHOD_WORK_PLANES_CREATE, METHOD_WORK_SURFACES_GET, METHOD_WORK_SURFACES_LIST,
        METHOD_WORK_SURFACES_RENAME, METHOD_WORK_SURFACES_SET_VISIBLE,
    },
};
use oblikovati_bdd::{
    AppProcess, BddArea, BddRunReport, BddWorld, LaunchMode, resolve_oblikovati_binary,
    surfacing_state::resolve_bdd_feature, write_bdd_run_report,
};
use serde_json::{Value, json};
use std::{path::Path, sync::Mutex};
use tempfile::TempDir;

static DISPLAY_LOCK: Mutex<()> = Mutex::new(());

fn call(proc: &AppProcess, method: &str, body: Value) -> Value {
    let raw = serde_json::to_vec(&body).expect("encode wire args");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|e| panic!("live wire call {method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode wire json")
}

fn line_curve(a: [f64; 3], b: [f64; 3]) -> Value {
    json!({
        "degree": 1,
        "knots": [0.0, 0.0, 1.0, 1.0],
        "controlPoints": [a, b],
        "weights": [1.0, 1.0]
    })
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
fn wave4_surfacing_live_workflow_save_reopen_and_capture() {
    let _guard = DISPLAY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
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
        json!({ "type": "part", "name": "Wave4SurfacingPart" }),
    )["id"]
        .as_u64()
        .expect("part doc id");

    // F01: Construction Work Plane datum
    let wp = call(
        &proc,
        METHOD_WORK_PLANES_CREATE,
        json!({ "kind": WORK_PLANE_OFFSET.0, "refs": ["origin/plane/xz"], "offset": "15 mm" }),
    );
    assert_eq!(wp["healthy"], true);

    // F04: Skin, Rail, and Surface Primitive
    let skin = call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "skin",
            "args": {
                "name": "HoodSkin",
                "sections": [
                    line_curve([0.0, 0.0, 0.0], [6.0, 0.0, 0.0]),
                    line_curve([0.0, 4.0, 0.5], [6.0, 4.0, 0.5])
                ]
            }
        }),
    );
    assert_eq!(skin["name"], "HoodSkin");

    let rail = call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "rail",
            "args": {
                "name": "FenderRail",
                "profile": line_curve([0.0, 4.0, 0.5], [0.0, 8.0, 0.2]),
                "rail1": line_curve([0.0, 4.0, 0.5], [6.0, 4.0, 0.5]),
                "rail2": line_curve([0.0, 8.0, 0.2], [6.0, 8.0, 0.2])
            }
        }),
    );
    assert_eq!(rail["name"], "FenderRail");

    let sphere = call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfacePrimitive",
            "args": { "name": "InspectSphere", "primitive": "sphere", "radius": 3.0 }
        }),
    );
    assert_eq!(sphere["name"], "InspectSphere");

    // WorkSurfaces list/get/rename/visibility
    let list = call(&proc, METHOD_WORK_SURFACES_LIST, json!({}));
    let surfaces = list["surfaces"].as_array().expect("surfaces array");
    assert!(surfaces.len() >= 3, "expected >=3 surfaces, got {list}");
    let srf_idx = surfaces[0]["index"].as_i64().expect("surface index");
    let first_key = surfaces[0]["ref"].as_str().expect("surface ref").to_owned();
    let second_key = surfaces[1]["ref"].as_str().expect("second ref").to_owned();
    let renamed = call(
        &proc,
        METHOD_WORK_SURFACES_RENAME,
        json!({ "index": srf_idx, "name": "HoodOuter" }),
    );
    assert_eq!(renamed["surface"]["name"], "HoodOuter");
    let vis = call(
        &proc,
        METHOD_WORK_SURFACES_SET_VISIBLE,
        json!({ "index": srf_idx, "visible": true }),
    );
    assert_eq!(vis["surface"]["visible"], true);
    let detail = call(&proc, METHOD_WORK_SURFACES_GET, json!({ "index": srf_idx }));
    assert_eq!(detail["surface"]["name"], "HoodOuter");

    // F02: Symmetric Modeling + F08 Diagnostic Shading + F13 Collections
    let sym = call(
        &proc,
        METHOD_SYMMETRY_SET,
        json!({
            "enabled": true,
            "workPlaneRef": "origin/plane/xz",
            "centerlineContinuity": "g1",
            "showZebra": true
        }),
    );
    assert_eq!(sym["enabled"], true);
    let sym_get = call(&proc, METHOD_SYMMETRY_GET, json!({}));
    assert_eq!(sym_get["showZebra"], true);
    call(
        &proc,
        METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
        json!({ "mode": "zebra" }),
    );
    let col = call(
        &proc,
        METHOD_COLLECTIONS_CREATE,
        json!({ "name": "ExteriorBody", "visible": true, "bodyKeys": [&first_key] }),
    );
    let col_id = col["collection"]["id"].as_str().expect("collection id");
    call(
        &proc,
        METHOD_COLLECTIONS_ASSIGN_BODIES,
        json!({ "id": col_id, "mode": "add", "bodyKeys": [&second_key] }),
    );
    let cols = call(&proc, METHOD_COLLECTIONS_LIST, json!({}));
    assert!(!cols["collections"].as_array().unwrap().is_empty());

    // Realize Symmetry + Undo/Redo round-trip
    let realized = call(
        &proc,
        METHOD_SYMMETRY_REALIZE,
        json!({ "stitch": true, "stitchTolerance": "0.1 mm", "name": "HoodMirror" }),
    );
    assert_eq!(realized["mirrorFeature"]["name"], "HoodMirror");
    let count_after_realize = call(&proc, METHOD_WORK_SURFACES_LIST, json!({}))["surfaces"]
        .as_array()
        .unwrap()
        .len();
    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    call(&proc, METHOD_TRANSACTION_REDO, json!({}));
    let count_after_redo = call(&proc, METHOD_WORK_SURFACES_LIST, json!({}))["surfaces"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(count_after_realize, count_after_redo);
    let catalog = call(&proc, METHOD_FEATURES_LIST, json!({}));
    assert!(!catalog["kinds"].as_array().unwrap().is_empty());

    // Live Vulkan capture + .opd save/reopen
    let png_path = tmp.path().join("wave4_surfacing.png");
    verify_vulkan_capture(&proc, &png_path);
    let opd_path = tmp.path().join("wave4_surfacing.opd");
    call(
        &proc,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "document": doc_id, "newFullDocumentName": opd_path.to_string_lossy() }),
    );
    assert!(opd_path.is_file(), "saved .opd must exist");
    let reopened = call(
        &proc,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": opd_path.to_string_lossy() }),
    );
    assert!(reopened["id"].as_u64().is_some());

    let bin = resolve_oblikovati_binary().unwrap_or_default();
    let report = BddRunReport::new(
        BddArea::SolidModel,
        Path::new("features/advanced-surfacing/integration.feature"),
        Some("wave4_surfacing_live_workflow_save_reopen_and_capture"),
        12,
        0,
        0,
        0,
        &bin,
        Vec::new(),
    );
    let written = write_bdd_run_report(tmp.path(), &report).expect("write report");
    assert!(written.is_file());
    proc.shutdown();
}

#[test]
fn wave4_surfacing_integration_feature_runs_live_when_available() {
    let _guard = DISPLAY_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let feature = resolve_bdd_feature("features/advanced-surfacing/integration.feature")
        .expect("resolve advanced-surfacing integration.feature");
    let Some(feature_path) = feature else {
        return;
    };
    let result = futures::executor::block_on(async move {
        BddWorld::cucumber()
            .max_concurrent_scenarios(1)
            .with_writer(writer::Basic::stdout().summarized().normalized())
            .with_default_cli()
            .fail_on_skipped()
            .after(|_, _, _, _, world| {
                Box::pin(async move {
                    if let Some(w) = world {
                        w.shutdown_app();
                    }
                })
            })
            .run(&feature_path)
            .await
    });
    assert!(
        !result.execution_has_failed() && result.passed_steps() > 0,
        "advanced-surfacing integration.feature failed: passed={} failed={} skipped={}",
        result.passed_steps(),
        result.failed_steps(),
        result.skipped_steps()
    );
}
