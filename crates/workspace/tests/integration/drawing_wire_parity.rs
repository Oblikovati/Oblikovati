// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for `#4301` Wave 1 Drawing wire parity:
//! extended views, dimensions, annotations/tables, title-block fields, drawing sketches,
//! undo/redo, `.odd` round-trip persistence, and named declines.

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct DrawingTestGuids(u64);

impl GuidSource for DrawingTestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("dddd0000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call(host: &dyn Caller, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode payload");
    let reply = host
        .call(method, &raw)
        .unwrap_or_else(|err| panic!("{method} failed: {err}"));
    serde_json::from_slice(&reply).expect("decode reply")
}

fn call_err(host: &dyn Caller, method: &str, payload: Value) -> String {
    let raw = serde_json::to_vec(&payload).expect("encode payload");
    host.call(method, &raw)
        .expect_err("expected named decline")
        .to_string()
}

fn seed_part_and_drawing(host: &dyn Caller, part_path: &str) {
    call(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "Bracket" }),
    );
    let sk = call(host, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }));
    let sid = sk["sketchIndex"].as_i64().unwrap();
    call(
        host,
        METHOD_SKETCH_RECTANGLE,
        json!({ "sketchIndex": sid, "width": "40 mm", "height": "30 mm" }),
    );
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": "extrude", "args": { "name": "Block1", "sketchIndex": sid, "distance": "20 mm" } }),
    );
    call(
        host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": part_path }),
    );
    call(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "drawing", "name": "BracketDwg" }),
    );
    call(
        host,
        METHOD_DRAWING_SET_MODEL_REFERENCE,
        json!({ "fullDocumentName": part_path }),
    );
}

fn verify_sheet_and_views(host: &dyn Caller) {
    call(
        host,
        METHOD_DRAWING_SET_TITLE_BLOCK,
        json!({ "sheet": "", "location": "bottomRight" }),
    );
    call(
        host,
        METHOD_DRAWING_SET_SHEET_REVISION,
        json!({ "sheet": "", "revision": "B" }),
    );
    let tb = call(
        host,
        METHOD_DRAWING_TITLE_BLOCK_FIELDS,
        json!({ "sheet": "" }),
    );
    assert!(!tb["definitionName"].as_str().unwrap_or_default().is_empty());
    let fields = tb["fields"].as_array().expect("title block fields");
    assert!(
        fields
            .iter()
            .any(|f| f["name"] == "Revision" && f["value"] == "B")
    );

    call(
        host,
        METHOD_DRAWING_ADD_DEFAULT_BORDER,
        json!({ "sheet": "", "hZones": 8, "vZones": 4, "hLabelMode": "numeric", "vLabelMode": "alphabetical" }),
    );
    let base = call(
        host,
        METHOD_DRAWING_VIEWS_ADD_BASE,
        json!({ "name": "Front", "orientation": "front", "scale": 1.0, "centerXmm": 120.0, "centerYmm": 140.0, "style": "hiddenLine" }),
    );
    assert!(base["view"]["visibleCount"].as_i64().unwrap() > 0);
    let proj = call(
        host,
        METHOD_DRAWING_VIEWS_ADD_PROJECTED,
        json!({ "name": "Right", "baseView": "Front", "direction": "right", "centerXmm": 240.0, "centerYmm": 140.0 }),
    );
    assert_eq!(proj["view"]["projected"], true);
    let aux = call(
        host,
        METHOD_DRAWING_VIEWS_ADD_AUXILIARY,
        json!({ "name": "Aux1", "parentView": "Front", "foldAngleDeg": 30.0, "centerXmm": 220.0, "centerYmm": 230.0 }),
    );
    assert_eq!(aux["view"]["type"], "auxiliary");
}

fn verify_view_modifiers_and_curves(host: &dyn Caller) {
    call(
        host,
        METHOD_DRAWING_VIEWS_ADD_BREAK,
        json!({ "name": "Break1", "parentView": "Front", "orientation": "vertical", "gapStartMm": -5.0, "gapEndMm": 5.0 }),
    );
    call(
        host,
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
        json!({ "name": "Breakout1", "parentView": "Front", "boundaryXmm": 120.0, "boundaryYmm": 140.0, "radiusMm": 8.0 }),
    );
    let cropped = call(
        host,
        METHOD_DRAWING_VIEWS_ADD_CROP,
        json!({ "view": "Right", "shape": "rectangle", "x0": 210.0, "y0": 110.0, "x1": 270.0, "y1": 170.0 }),
    );
    assert_eq!(find_view(&cropped, "Right")["cropCount"], 1);
    let uncropped = call(
        host,
        METHOD_DRAWING_VIEWS_REMOVE_CROP,
        json!({ "view": "Right" }),
    );
    assert_eq!(
        find_view(&uncropped, "Right")["cropCount"]
            .as_i64()
            .unwrap_or(0),
        0
    );
    call(
        host,
        METHOD_DRAWING_VIEWS_ADD_SLICE,
        json!({ "name": "Slice1", "parentView": "Front", "x1": 110.0, "y1": 120.0, "x2": 130.0, "y2": 160.0 }),
    );
    let aligned = call(
        host,
        METHOD_DRAWING_VIEWS_ALIGN,
        json!({ "name": "Right", "anchorView": "Front", "alignment": "horizontal", "justification": "center" }),
    );
    let right = find_view(&aligned, "Right");
    assert_eq!(right["aligned"], true);
    assert_eq!(right["alignedTo"], "Front");
    let disp = call(
        host,
        METHOD_DRAWING_VIEWS_SET_DISPLAY,
        json!({ "name": "Front", "displayTangentEdges": false }),
    );
    assert_eq!(find_view(&disp, "Front")["displayTangentEdges"], false);
    let curves = call(
        host,
        METHOD_DRAWING_VIEWS_CURVES,
        json!({ "view": "Front" }),
    );
    assert!(!curves["segments"].as_array().unwrap().is_empty());
}

fn find_view<'a>(reply: &'a Value, name: &str) -> &'a Value {
    reply["views"]
        .as_array()
        .expect("views array")
        .iter()
        .find(|v| v["name"] == name)
        .unwrap_or_else(|| panic!("missing view {name}"))
}

fn verify_dimensions(host: &dyn Caller) {
    let lin = call(
        host,
        METHOD_DRAWING_DIMENSIONS_ADD_LINEAR,
        json!({ "name": "DimLen", "viewName": "Front", "type": "horizontal", "x1": 100.0, "y1": 125.0, "x2": 140.0, "y2": 125.0, "offsetMm": 12.0 }),
    );
    assert!((lin["dimension"]["valueMm"].as_f64().unwrap() - 40.0).abs() < 1e-6);
    let rad = call(
        host,
        METHOD_DRAWING_DIMENSIONS_ADD_RADIAL,
        json!({ "name": "DimRad", "viewName": "Front", "pickXmm": 130.0, "pickYmm": 140.0 }),
    );
    assert_eq!(rad["dimension"]["type"], "radius");
    let base = call(
        host,
        METHOD_DRAWING_DIMENSIONS_ADD_BASELINE,
        json!({ "viewName": "Front", "type": "horizontal", "points": [[100.0, 125.0], [120.0, 125.0], [140.0, 125.0]] }),
    );
    assert_eq!(base["dimensions"].as_array().unwrap().len(), 2);
    let chain = call(
        host,
        METHOD_DRAWING_DIMENSIONS_ADD_CHAIN,
        json!({ "viewName": "Front", "type": "vertical", "points": [[100.0, 125.0], [100.0, 140.0], [100.0, 155.0]] }),
    );
    assert_eq!(chain["dimensions"].as_array().unwrap().len(), 2);
    let ord = call(
        host,
        METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE,
        json!({ "viewName": "Front", "axis": "horizontal", "datum": [100.0, 125.0], "points": [[115.0, 125.0], [140.0, 125.0]] }),
    );
    assert_eq!(ord["dimensions"].as_array().unwrap().len(), 2);
    let tol = call(
        host,
        METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE,
        json!({ "name": "DimLen", "tolerance": { "type": 1, "plus": 0.1, "minus": 0.1, "precision": 2 } }),
    );
    assert!(tol["dimension"]["tolerance"].is_object());
    let insp = call(
        host,
        METHOD_DRAWING_DIMENSIONS_SET_INSPECTION,
        json!({ "name": "DimLen", "inspection": { "shape": 1, "label": "QA-1", "rate": "100%" } }),
    );
    assert_eq!(insp["dimension"]["inspection"]["label"], "QA-1");
    let styled = call(
        host,
        METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE,
        json!({ "name": "DimLen", "prefix": "L=", "suffix": " TYP" }),
    );
    assert_eq!(styled["dimension"]["prefix"], "L=");
    assert_eq!(styled["dimension"]["suffix"], " TYP");
    let after = call(
        host,
        METHOD_DRAWING_DIMENSIONS_DELETE,
        json!({ "name": "DimRad" }),
    );
    assert_eq!(after["dimensions"].as_array().unwrap().len(), 7);
}

fn verify_annotations_and_sketches(host: &dyn Caller) {
    call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE,
        json!({ "name": "NotesTable", "xmm": 40.0, "ymm": 220.0, "headers": ["Item", "Spec"], "rows": [["1", "Anodize"]] }),
    );
    call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST,
        json!({ "name": "BOM1", "xmm": 280.0, "ymm": 240.0 }),
    );
    call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_REV_TABLE,
        json!({ "name": "RevTable1", "xmm": 280.0, "ymm": 270.0, "rows": [{ "revision": "A", "date": "2026-12-10", "description": "Init" }] }),
    );
    call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_REV_TAG,
        json!({ "name": "RevTag1", "xmm": 160.0, "ymm": 160.0, "revision": "B" }),
    );
    call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_REVISION_CLOUD,
        json!({ "name": "RevCloud1", "xmm": 160.0, "ymm": 160.0, "widthMm": 24.0, "heightMm": 16.0, "tag": "B" }),
    );
    call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_DATUM,
        json!({ "name": "DatumA", "xmm": 120.0, "ymm": 115.0, "letter": "A" }),
    );
    call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_FCF,
        json!({ "name": "FCF1", "xmm": 150.0, "ymm": 115.0, "characteristic": "flatness", "tolerance": "0.05", "datums": ["A"] }),
    );
    call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_SURFACE_TEXT,
        json!({ "name": "Surf1", "xmm": 150.0, "ymm": 170.0, "roughness": "Ra 1.6", "materialRemoval": "required" }),
    );
    let sk = call(
        host,
        METHOD_DRAWING_SKETCHES_ADD,
        json!({ "name": "MarkupSketch" }),
    );
    assert_eq!(sk["sketch"]["name"], "MarkupSketch");
    call(
        host,
        METHOD_DRAWING_SKETCHES_ADD_ENTITY,
        json!({ "sketchName": "MarkupSketch", "kind": "line", "points": [[20.0, 20.0], [60.0, 20.0]], "radius": 0.0 }),
    );
    let hatched = call(
        host,
        METHOD_DRAWING_SKETCHES_ADD_HATCH,
        json!({ "sketchName": "MarkupSketch", "xmm": 25.0, "ymm": 25.0, "widthMm": 20.0, "heightMm": 12.0, "pattern": "ansi31", "scaleMm": 3.0 }),
    );
    assert_eq!(hatched["sketch"]["entityCount"], 2);
}

#[test]
fn drawing_wire_parity_round_trips_views_dimensions_annotations_and_sketches() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DrawingTestGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    seed_part_and_drawing(&host, "bracket.opd");
    verify_sheet_and_views(&host);
    verify_view_modifiers_and_curves(&host);
    verify_dimensions(&host);
    verify_annotations_and_sketches(&host);

    // Undo and redo the last drawing sketch hatch mutation.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    let undone = call(&host, METHOD_DRAWING_SKETCHES_LIST, json!({}));
    assert_eq!(undone["sketches"][0]["entityCount"], 1);
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    let redone = call(&host, METHOD_DRAWING_SKETCHES_LIST, json!({}));
    assert_eq!(redone["sketches"][0]["entityCount"], 2);

    // Save and reopen `.odd` in the same in-memory filesystem.
    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "bracket.odd" }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": "bracket.odd" }),
    );
    let views = call(&host, METHOD_DRAWING_VIEWS_LIST, json!({}));
    assert_eq!(views["views"].as_array().unwrap().len(), 3);
    let dims = call(&host, METHOD_DRAWING_DIMENSIONS_LIST, json!({}));
    assert_eq!(dims["dimensions"].as_array().unwrap().len(), 7);
    let anns = call(&host, METHOD_DRAWING_ANNOTATIONS_LIST, json!({}));
    assert!(anns["annotations"].as_array().unwrap().len() >= 15);
    let sketches = call(&host, METHOD_DRAWING_SKETCHES_LIST, json!({}));
    assert_eq!(sketches["sketches"].as_array().unwrap().len(), 1);
    assert_eq!(sketches["sketches"][0]["entityCount"], 2);
}

#[test]
fn drawing_wire_parity_rejects_invalid_inputs_with_named_declines() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DrawingTestGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "drawing", "name": "BadDwg" }),
    );
    let err_view = call_err(
        &host,
        METHOD_DRAWING_VIEWS_CURVES,
        json!({ "view": "NoSuchView" }),
    );
    assert!(
        err_view.contains("NoSuchView"),
        "unexpected error: {err_view}"
    );
    let err_dim = call_err(
        &host,
        METHOD_DRAWING_DIMENSIONS_DELETE,
        json!({ "name": "NoSuchDim" }),
    );
    assert!(err_dim.contains("NoSuchDim"), "unexpected error: {err_dim}");
}
