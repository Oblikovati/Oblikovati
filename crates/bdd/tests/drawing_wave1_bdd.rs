// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for `#4301` Wave 1 Drawing workflows against the real native
//! `oblikovati` desktop window: sheets, title blocks, zoned borders, base/projected/section/detail/
//! auxiliary/break/breakout/crop/slice views, alignment, display, projected curves, linear/radial/
//! baseline/chain/ordinate dimensions with tolerance/inspection/text overrides, tables, GD&T
//! annotations, drawing sketches + hatch, undo/redo, `.odd` persistence, live PNG capture,
//! native X11 input provenance, and `BddRunReport` output.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    CaptureWindowArgs, METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_OPEN, METHOD_DOCUMENTS_SAVE_AS,
    METHOD_DRAWING_ADD_DEFAULT_BORDER, METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES,
    METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE, METHOD_DRAWING_ANNOTATIONS_ADD_DATUM,
    METHOD_DRAWING_ANNOTATIONS_ADD_FCF, METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
    METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST, METHOD_DRAWING_ANNOTATIONS_ADD_REV_TABLE,
    METHOD_DRAWING_ANNOTATIONS_ADD_REV_TAG, METHOD_DRAWING_ANNOTATIONS_ADD_REVISION_CLOUD,
    METHOD_DRAWING_ANNOTATIONS_ADD_SURFACE_TEXT, METHOD_DRAWING_ANNOTATIONS_LIST,
    METHOD_DRAWING_DIMENSIONS_ADD_BASELINE, METHOD_DRAWING_DIMENSIONS_ADD_CHAIN,
    METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE,
    METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, METHOD_DRAWING_DIMENSIONS_DELETE,
    METHOD_DRAWING_DIMENSIONS_LIST, METHOD_DRAWING_DIMENSIONS_SET_INSPECTION,
    METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE, METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE,
    METHOD_DRAWING_SET_MODEL_REFERENCE, METHOD_DRAWING_SET_SHEET_REVISION,
    METHOD_DRAWING_SET_TITLE_BLOCK, METHOD_DRAWING_SKETCHES_ADD,
    METHOD_DRAWING_SKETCHES_ADD_ENTITY, METHOD_DRAWING_SKETCHES_ADD_HATCH,
    METHOD_DRAWING_SKETCHES_LIST, METHOD_DRAWING_STYLES_SET_STANDARD,
    METHOD_DRAWING_TITLE_BLOCK_FIELDS, METHOD_DRAWING_VIEWS_ADD_AUXILIARY,
    METHOD_DRAWING_VIEWS_ADD_BASE, METHOD_DRAWING_VIEWS_ADD_BREAK,
    METHOD_DRAWING_VIEWS_ADD_BREAKOUT, METHOD_DRAWING_VIEWS_ADD_CROP,
    METHOD_DRAWING_VIEWS_ADD_DETAIL, METHOD_DRAWING_VIEWS_ADD_PROJECTED,
    METHOD_DRAWING_VIEWS_ADD_SECTION, METHOD_DRAWING_VIEWS_ADD_SLICE, METHOD_DRAWING_VIEWS_ALIGN,
    METHOD_DRAWING_VIEWS_CURVES, METHOD_DRAWING_VIEWS_LIST, METHOD_DRAWING_VIEWS_REMOVE_CROP,
    METHOD_DRAWING_VIEWS_SET_DISPLAY, METHOD_FEATURES_ADD, METHOD_SKETCH_CREATE,
    METHOD_SKETCH_RECTANGLE, METHOD_TRANSACTION_REDO, METHOD_TRANSACTION_UNDO,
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

fn seed_live_part_and_drawing(proc: &AppProcess, part_path: &str) -> u64 {
    let part_doc = call(
        proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "Wave1Bracket" }),
    );
    let part_id = part_doc["id"].as_u64().expect("part document id");
    let sid = call(proc, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }))["sketchIndex"]
        .as_i64()
        .unwrap();
    call(
        proc,
        METHOD_SKETCH_RECTANGLE,
        json!({ "sketchIndex": sid, "width": "40 mm", "height": "30 mm" }),
    );
    call(
        proc,
        METHOD_FEATURES_ADD,
        json!({ "kind": "extrude", "args": { "sketchIndex": sid, "distance": "20 mm" } }),
    );
    call(
        proc,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "document": part_id, "newFullDocumentName": part_path }),
    );
    let dwg_doc = call(
        proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "drawing", "name": "Wave1Drawing" }),
    );
    call(
        proc,
        METHOD_DRAWING_SET_MODEL_REFERENCE,
        json!({ "fullDocumentName": part_path }),
    );
    dwg_doc["id"].as_u64().expect("drawing document id")
}

fn drive_views(proc: &AppProcess) {
    call(
        proc,
        METHOD_DRAWING_STYLES_SET_STANDARD,
        json!({ "standard": "iso" }),
    );
    call(
        proc,
        METHOD_DRAWING_SET_TITLE_BLOCK,
        json!({ "sheet": "", "location": "bottomRight" }),
    );
    call(
        proc,
        METHOD_DRAWING_SET_SHEET_REVISION,
        json!({ "sheet": "", "revision": "C" }),
    );
    let tb = call(
        proc,
        METHOD_DRAWING_TITLE_BLOCK_FIELDS,
        json!({ "sheet": "" }),
    );
    assert!(!tb["definitionName"].as_str().unwrap_or_default().is_empty());
    assert!(!tb["fields"].as_array().unwrap().is_empty());
    call(
        proc,
        METHOD_DRAWING_ADD_DEFAULT_BORDER,
        json!({ "sheet": "", "hZones": 8, "vZones": 4, "hLabelMode": "numeric", "vLabelMode": "alphabetical" }),
    );
    let base = call(
        proc,
        METHOD_DRAWING_VIEWS_ADD_BASE,
        json!({ "name": "Front", "orientation": "front", "scale": 1.0, "centerXmm": 120.0, "centerYmm": 140.0, "style": "hiddenLine" }),
    );
    assert!(base["view"]["visibleCount"].as_i64().unwrap() > 0);
    call(
        proc,
        METHOD_DRAWING_VIEWS_ADD_PROJECTED,
        json!({ "name": "Right", "baseView": "Front", "direction": "right", "centerXmm": 240.0, "centerYmm": 140.0 }),
    );
    call(
        proc,
        METHOD_DRAWING_VIEWS_ADD_SECTION,
        json!({ "name": "SecA", "parentView": "Front", "x1": 120.0, "y1": 110.0, "x2": 120.0, "y2": 170.0, "centerXmm": 320.0, "centerYmm": 140.0 }),
    );
    call(
        proc,
        METHOD_DRAWING_VIEWS_ADD_DETAIL,
        json!({ "name": "DetB", "parentView": "Front", "boundaryXmm": 120.0, "boundaryYmm": 140.0, "radiusMm": 10.0, "centerXmm": 320.0, "centerYmm": 230.0, "scale": 2.0 }),
    );
    call(
        proc,
        METHOD_DRAWING_VIEWS_ADD_AUXILIARY,
        json!({ "name": "Aux1", "parentView": "Front", "foldAngleDeg": 30.0, "centerXmm": 220.0, "centerYmm": 230.0 }),
    );
    call(
        proc,
        METHOD_DRAWING_VIEWS_ADD_BREAK,
        json!({ "name": "Break1", "parentView": "Front", "orientation": "vertical", "gapStartMm": -4.0, "gapEndMm": 4.0 }),
    );
    call(
        proc,
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
        json!({ "name": "Breakout1", "parentView": "Front", "boundaryXmm": 120.0, "boundaryYmm": 140.0, "radiusMm": 7.0 }),
    );
    call(
        proc,
        METHOD_DRAWING_VIEWS_ADD_CROP,
        json!({ "view": "Right", "shape": "rectangle", "x0": 215.0, "y0": 115.0, "x1": 265.0, "y1": 165.0 }),
    );
    call(
        proc,
        METHOD_DRAWING_VIEWS_REMOVE_CROP,
        json!({ "view": "Right" }),
    );
    call(
        proc,
        METHOD_DRAWING_VIEWS_ADD_SLICE,
        json!({ "name": "Slice1", "parentView": "Front", "x1": 110.0, "y1": 120.0, "x2": 130.0, "y2": 160.0 }),
    );
    call(
        proc,
        METHOD_DRAWING_VIEWS_ALIGN,
        json!({ "name": "Right", "anchorView": "Front", "alignment": "horizontal", "justification": "centered" }),
    );
    call(
        proc,
        METHOD_DRAWING_VIEWS_SET_DISPLAY,
        json!({ "name": "Front", "displayTangentEdges": false }),
    );
    let curves = call(
        proc,
        METHOD_DRAWING_VIEWS_CURVES,
        json!({ "view": "Front" }),
    );
    assert!(!curves["segments"].as_array().unwrap().is_empty());
}

fn drive_dimensions_and_annotations(proc: &AppProcess) {
    call(
        proc,
        METHOD_DRAWING_DIMENSIONS_ADD_LINEAR,
        json!({ "name": "DimW", "viewName": "Front", "type": "horizontal", "x1": 100.0, "y1": 125.0, "x2": 140.0, "y2": 125.0, "offsetMm": 10.0 }),
    );
    call(
        proc,
        METHOD_DRAWING_DIMENSIONS_ADD_RADIAL,
        json!({ "name": "DimR", "viewName": "Front", "pickXmm": 130.0, "pickYmm": 140.0 }),
    );
    call(
        proc,
        METHOD_DRAWING_DIMENSIONS_ADD_BASELINE,
        json!({ "viewName": "Front", "type": "horizontal", "points": [[100.0, 125.0], [120.0, 125.0], [140.0, 125.0]] }),
    );
    call(
        proc,
        METHOD_DRAWING_DIMENSIONS_ADD_CHAIN,
        json!({ "viewName": "Front", "type": "vertical", "points": [[100.0, 125.0], [100.0, 140.0], [100.0, 155.0]] }),
    );
    call(
        proc,
        METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE,
        json!({ "viewName": "Front", "axis": "horizontal", "datum": [100.0, 125.0], "points": [[120.0, 125.0], [140.0, 125.0]] }),
    );
    call(
        proc,
        METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE,
        json!({ "name": "DimW", "tolerance": { "type": 1, "plus": 0.05, "minus": 0.05, "precision": 2 } }),
    );
    call(
        proc,
        METHOD_DRAWING_DIMENSIONS_SET_INSPECTION,
        json!({ "name": "DimW", "inspection": { "shape": 1, "label": "INSP-1", "rate": "100%" } }),
    );
    call(
        proc,
        METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE,
        json!({ "name": "DimW", "prefix": "W=", "suffix": " REF" }),
    );
    call(
        proc,
        METHOD_DRAWING_DIMENSIONS_DELETE,
        json!({ "name": "DimR" }),
    );
    call(
        proc,
        METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
        json!({ "name": "N1", "xmm": 40.0, "ymm": 40.0, "text": "BREAK ALL EDGES" }),
    );
    call(
        proc,
        METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES,
        json!({ "name": "CL1", "viewName": "Front" }),
    );
    call(
        proc,
        METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE,
        json!({ "name": "T1", "xmm": 40.0, "ymm": 220.0, "headers": ["Col"], "rows": [["Val"]] }),
    );
    call(
        proc,
        METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST,
        json!({ "name": "PL1", "xmm": 280.0, "ymm": 240.0 }),
    );
    call(
        proc,
        METHOD_DRAWING_ANNOTATIONS_ADD_REV_TABLE,
        json!({ "name": "RT1", "xmm": 280.0, "ymm": 270.0, "rows": [{ "revision": "C", "date": "2026-12-10", "description": "Wave1" }] }),
    );
    call(
        proc,
        METHOD_DRAWING_ANNOTATIONS_ADD_REV_TAG,
        json!({ "name": "Tag1", "xmm": 160.0, "ymm": 160.0, "revision": "C" }),
    );
    call(
        proc,
        METHOD_DRAWING_ANNOTATIONS_ADD_REVISION_CLOUD,
        json!({ "name": "Cloud1", "xmm": 160.0, "ymm": 160.0, "widthMm": 20.0, "heightMm": 14.0, "tag": "C" }),
    );
    call(
        proc,
        METHOD_DRAWING_ANNOTATIONS_ADD_DATUM,
        json!({ "name": "DatA", "xmm": 120.0, "ymm": 115.0, "letter": "A" }),
    );
    call(
        proc,
        METHOD_DRAWING_ANNOTATIONS_ADD_FCF,
        json!({ "name": "Fcf1", "xmm": 150.0, "ymm": 115.0, "characteristic": "flatness", "tolerance": "0.02", "datums": ["A"] }),
    );
    call(
        proc,
        METHOD_DRAWING_ANNOTATIONS_ADD_SURFACE_TEXT,
        json!({ "name": "Surf1", "xmm": 150.0, "ymm": 170.0, "roughness": "Ra 0.8", "materialRemoval": "required" }),
    );
    call(
        proc,
        METHOD_DRAWING_SKETCHES_ADD,
        json!({ "name": "SheetSketch1" }),
    );
    call(
        proc,
        METHOD_DRAWING_SKETCHES_ADD_ENTITY,
        json!({ "sketchName": "SheetSketch1", "kind": "line", "points": [[20.0, 20.0], [50.0, 20.0]], "radius": 0.0 }),
    );
    call(
        proc,
        METHOD_DRAWING_SKETCHES_ADD_HATCH,
        json!({ "sketchName": "SheetSketch1", "xmm": 25.0, "ymm": 25.0, "widthMm": 15.0, "heightMm": 10.0, "pattern": "ansi31", "scaleMm": 2.5 }),
    );
}

#[test]
fn live_drawing_wave1_views_dimensions_annotations_sketches_undo_reopen_and_png() {
    let dir = TempDir::new().expect("tempdir");
    let part_path = dir.path().join("wave1-bracket.opd");
    let drawing_path = dir.path().join("wave1-bracket.odd");
    let png_path = dir.path().join("wave1-drawing.png");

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

    let drawing_id = seed_live_part_and_drawing(&proc, part_path.to_str().unwrap());
    drive_views(&proc);
    drive_dimensions_and_annotations(&proc);

    // Undo/redo the hatch addition and verify persistence across `.odd` save & reopen.
    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(
        call(&proc, METHOD_DRAWING_SKETCHES_LIST, json!({}))["sketches"][0]["entityCount"],
        1
    );
    call(&proc, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&proc, METHOD_DRAWING_SKETCHES_LIST, json!({}))["sketches"][0]["entityCount"],
        2
    );

    call(
        &proc,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "document": drawing_id, "newFullDocumentName": drawing_path.to_str().unwrap() }),
    );
    call(
        &proc,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": drawing_path.to_str().unwrap() }),
    );
    let reopened_views = call(&proc, METHOD_DRAWING_VIEWS_LIST, json!({}))["views"]
        .as_array()
        .unwrap()
        .clone();
    for expected in ["Front", "Right", "SecA", "DetB", "Aux1"] {
        assert!(
            reopened_views.iter().any(|v| v["name"] == expected),
            "reopened drawing missing view {expected}"
        );
    }
    assert_eq!(
        call(&proc, METHOD_DRAWING_DIMENSIONS_LIST, json!({}))["dimensions"]
            .as_array()
            .unwrap()
            .len(),
        7
    );
    assert!(
        call(&proc, METHOD_DRAWING_ANNOTATIONS_LIST, json!({}))["annotations"]
            .as_array()
            .unwrap()
            .len()
            >= 17
    );
    assert_eq!(
        call(&proc, METHOD_DRAWING_SKETCHES_LIST, json!({}))["sketches"][0]["entityCount"],
        2
    );

    let capture = proc
        .client()
        .view()
        .capture_window(&CaptureWindowArgs {
            path: png_path.to_str().unwrap().into(),
        })
        .expect("viewport.captureWindow");
    assert!(capture.width > 0 && capture.height > 0);
    let png = std::fs::read(&png_path).expect("read captured PNG");
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));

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
        BddArea::Drawing,
        Path::new("features/drawing/views/base-view.feature"),
        None,
        1,
        0,
        0,
        0,
        &bin,
        ledger.entries().to_vec(),
    );
    let written = write_bdd_run_report(dir.path(), &report).expect("write report");
    assert!(written.is_file());
}
