// SPDX-License-Identifier: GPL-2.0-only
//! Wave 2 (`#4302`) live black-box desktop acceptance test exercising the full Assembly
//! workflow through the real native `oblikovati` window over public `oblikovati-api` wire
//! calls, native Vulkan capture, undo/redo, `.oad` save/reopen, and `BddRunReport`.
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::{
    CaptureViewportArgs, METHOD_ASSEMBLY_ADD_VIRTUAL, METHOD_ASSEMBLY_BOM_EXPORT,
    METHOD_ASSEMBLY_BOM_VIEW, METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
    METHOD_ASSEMBLY_CONSTRAINTS_HEALTH, METHOD_ASSEMBLY_CONSTRAINTS_LIST,
    METHOD_ASSEMBLY_CONSTRAINTS_SOLVE, METHOD_ASSEMBLY_COPY, METHOD_ASSEMBLY_GROUND,
    METHOD_ASSEMBLY_JOINTS_ADD_RIGID, METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
    METHOD_ASSEMBLY_JOINTS_ADD_SLIDER, METHOD_ASSEMBLY_JOINTS_LIST,
    METHOD_ASSEMBLY_JOINTS_SET_FLIP, METHOD_ASSEMBLY_JOINTS_SET_STATE, METHOD_ASSEMBLY_MIRROR,
    METHOD_ASSEMBLY_OCCURRENCES, METHOD_ASSEMBLY_PATTERN_CREATE, METHOD_ASSEMBLY_PATTERN_LIST,
    METHOD_ASSEMBLY_PLACE, METHOD_ASSEMBLY_SET_BOM_STRUCTURE, METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
    METHOD_ASSEMBLY_SET_VISIBLE, METHOD_ASSEMBLY_SUPPRESS, METHOD_ASSEMBLY_TRANSFORM,
    METHOD_DOCUMENTS_ACTIVATE, METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_OPEN,
    METHOD_DOCUMENTS_SAVE_AS, METHOD_FEATURES_ADD, METHOD_SKETCH_CREATE, METHOD_SKETCH_RECTANGLE,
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

fn geom_ref(occ: u64, entity: &str, dir: [f64; 3]) -> Value {
    json!({
        "occurrence": occ,
        "entity": entity,
        "kind": "face",
        "point": [0.0, 0.0, 0.0],
        "direction": dir,
    })
}

fn translation(tx: f64, ty: f64, tz: f64) -> Value {
    json!([
        1.0, 0.0, 0.0, tx, //
        0.0, 1.0, 0.0, ty, //
        0.0, 0.0, 1.0, tz, //
        0.0, 0.0, 0.0, 1.0,
    ])
}

fn seed_live_assembly(proc: &AppProcess, tmp: &Path) -> (u64, u64, u64) {
    let part = call(
        proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "Wave2Block" }),
    );
    let part_id = part["id"].as_u64().expect("part doc id");
    let sid = call(proc, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }))["sketchIndex"]
        .as_i64()
        .unwrap_or(0);
    call(
        proc,
        METHOD_SKETCH_RECTANGLE,
        json!({ "sketchIndex": sid, "width": "40 mm", "height": "25 mm" }),
    );
    call(
        proc,
        METHOD_FEATURES_ADD,
        json!({ "kind": "extrude", "args": { "sketchIndex": sid, "distance": "15 mm" } }),
    );
    let part_path = tmp.join("Wave2Block.opd");
    call(
        proc,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "document": part_id, "newFullDocumentName": part_path.to_str().unwrap() }),
    );
    let asm = call(
        proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "assembly", "name": "Wave2Assembly" }),
    );
    let asm_id = asm["id"].as_u64().expect("assembly doc id");
    call(proc, METHOD_DOCUMENTS_ACTIVATE, json!({ "id": asm_id }));
    let occ1 = call(
        proc,
        METHOD_ASSEMBLY_PLACE,
        json!({ "document": part_id, "name": "Block:1", "transform": translation(0.0, 0.0, 0.0) }),
    )["occurrence"]["id"]
        .as_u64()
        .expect("occ1 id");
    let occ2 = call(
        proc,
        METHOD_ASSEMBLY_PLACE,
        json!({ "document": part_id, "name": "Block:2", "transform": translation(6.0, 0.0, 0.0) }),
    )["occurrence"]["id"]
        .as_u64()
        .expect("occ2 id");
    (asm_id, occ1, occ2)
}

fn exercise_occurrences_and_relations(proc: &AppProcess, occ1: u64, occ2: u64) {
    call(
        proc,
        METHOD_ASSEMBLY_GROUND,
        json!({ "id": occ1, "grounded": true }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_SET_VISIBLE,
        json!({ "id": occ2, "visible": false }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_SET_VISIBLE,
        json!({ "id": occ2, "visible": true }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
        json!({ "id": occ2, "enabled": false }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
        json!({ "id": occ2, "enabled": true }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_SUPPRESS,
        json!({ "id": occ2, "suppressed": true }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_SUPPRESS,
        json!({ "id": occ2, "suppressed": false }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_TRANSFORM,
        json!({ "id": occ2, "transform": translation(8.0, 0.0, 0.0) }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_ADD_VIRTUAL,
        json!({ "name": "Lubricant:1", "partNumber": "LUBE-01", "structure": "normal" }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_SET_BOM_STRUCTURE,
        json!({ "occurrence": occ2, "structure": "purchased" }),
    );
    let a = geom_ref(occ1, "face:1", [0.0, 0.0, 1.0]);
    let b = geom_ref(occ2, "face:2", [0.0, 0.0, -1.0]);
    call(
        proc,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
        json!({ "a": a, "b": b, "offset": 0.0 }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
        json!({ "a": a, "b": b, "offset": 0.5 }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
        json!({ "a": a, "b": b, "angle": 0.25, "solution": "directed" }),
    );
    let clist = call(proc, METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}));
    assert_eq!(clist["constraints"].as_array().map_or(0, Vec::len), 3);
    call(proc, METHOD_ASSEMBLY_CONSTRAINTS_HEALTH, json!({}));
    call(proc, METHOD_ASSEMBLY_CONSTRAINTS_SOLVE, json!({}));

    let j1 = call(
        proc,
        METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
        json!({ "a": a, "b": b, "gap": 0.0 }),
    );
    let j1_id = j1["joint"]["id"].as_u64().expect("joint id");
    call(
        proc,
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        json!({ "a": a, "b": b, "gap": 0.0 }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
        json!({ "a": a, "b": b, "gap": 0.2 }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_JOINTS_SET_FLIP,
        json!({ "id": j1_id, "flip": true }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_JOINTS_SET_STATE,
        json!({ "id": j1_id, "gap": 0.1 }),
    );
    let jlist = call(proc, METHOD_ASSEMBLY_JOINTS_LIST, json!({}));
    assert_eq!(jlist["joints"].as_array().map_or(0, Vec::len), 3);
}

fn exercise_patterns_replication_and_bom(proc: &AppProcess, occ2: u64) {
    call(
        proc,
        METHOD_ASSEMBLY_PATTERN_CREATE,
        json!({
            "kind": "rectangular",
            "seed": occ2,
            "count1": 2,
            "spacing1": 5.0,
            "direction1": [1.0, 0.0, 0.0],
            "count2": 1,
            "spacing2": 0.0,
            "direction2": [0.0, 1.0, 0.0],
        }),
    );
    let pats = call(proc, METHOD_ASSEMBLY_PATTERN_LIST, json!({}));
    assert_eq!(pats["patterns"].as_array().map_or(0, Vec::len), 1);
    call(
        proc,
        METHOD_ASSEMBLY_COPY,
        json!({ "sources": [occ2], "includeRelationships": false }),
    );
    call(
        proc,
        METHOD_ASSEMBLY_MIRROR,
        json!({ "sources": [occ2], "origin": [0.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0] }),
    );
    let structured = call(
        proc,
        METHOD_ASSEMBLY_BOM_VIEW,
        json!({ "view": "structured" }),
    );
    assert!(!structured["rows"].as_array().expect("bom rows").is_empty());
    let csv = call(
        proc,
        METHOD_ASSEMBLY_BOM_EXPORT,
        json!({ "view": "partsOnly" }),
    );
    assert!(
        csv["csv"]
            .as_str()
            .is_some_and(|s| s.contains("Part Number"))
    );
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
fn wave2_assembly_live_workflow_save_reopen_and_capture() {
    let tmp = TempDir::new().expect("tempdir");
    let mut proc = AppProcess::spawn(LaunchMode::from_env(), &[]).expect("spawn live oblikovati");
    #[cfg(target_os = "linux")]
    if LaunchMode::from_env() == LaunchMode::LiveWindowTcp {
        let win = proc.wait_for_os_window(150).expect("live OS window");
        assert!(!win.title.is_empty());
    }

    let (asm_id, occ1, occ2) = seed_live_assembly(&proc, tmp.path());
    exercise_occurrences_and_relations(&proc, occ1, occ2);
    exercise_patterns_replication_and_bom(&proc, occ2);

    let occs_before = call(&proc, METHOD_ASSEMBLY_OCCURRENCES, json!({}))["occurrences"]
        .as_array()
        .map_or(0, Vec::len);
    assert!(
        occs_before >= 4,
        "expected >=4 occurrences, got {occs_before}"
    );

    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    call(&proc, METHOD_TRANSACTION_REDO, json!({}));

    let png_path = tmp.path().join("wave2-assembly-live.png");
    verify_vulkan_capture(&proc, &png_path);

    let asm_path = tmp.path().join("Wave2Assembly.oad");
    call(
        &proc,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "document": asm_id, "newFullDocumentName": asm_path.to_str().unwrap() }),
    );
    let reopened = call(
        &proc,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": asm_path.to_str().unwrap() }),
    );
    assert!(reopened["id"].as_u64().is_some());

    let bin = resolve_oblikovati_binary().unwrap_or_default();
    let report = BddRunReport::new(
        BddArea::Assembly,
        &asm_path,
        Some("Wave 2 Assembly live showcase"),
        32,
        0,
        0,
        0,
        &bin,
        Vec::new(),
    );
    let report_path = write_bdd_run_report(tmp.path(), &report).expect("write wave2 report");
    assert!(report_path.is_file());
    proc.shutdown();
}
