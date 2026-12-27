// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for the 15 extended `drawing.*` wire endpoints
//! (sheet formats, draft views, angular/arc/retrievable dimensions, markup annotations, DXF decline).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct ExtDrawingGuids(u64);

impl GuidSource for ExtDrawingGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("eeee0000-0000-4000-8000-{:012x}", self.0)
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

fn seed_parametric_part_and_drawing(host: &dyn Caller) {
    call(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "Plate" }),
    );
    call(
        host,
        METHOD_PARAMETERS_ADD,
        json!({ "name": "PlateWidth", "expression": "50 mm" }),
    );
    call(
        host,
        METHOD_PARAMETERS_ADD,
        json!({ "name": "PlateHeight", "expression": "30 mm" }),
    );
    let sk = call(host, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }));
    let sid = sk["sketchIndex"].as_i64().unwrap();
    call(
        host,
        METHOD_SKETCH_RECTANGLE,
        json!({ "sketchIndex": sid, "width": "PlateWidth", "height": "PlateHeight" }),
    );
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": "extrude", "args": { "name": "Pad1", "sketchIndex": sid, "distance": "10 mm" } }),
    );
    call(
        host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "plate.opd" }),
    );
    call(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "drawing", "name": "PlateDwg" }),
    );
    call(
        host,
        METHOD_DRAWING_SET_MODEL_REFERENCE,
        json!({ "fullDocumentName": "plate.opd" }),
    );
}

fn verify_sheet_formats_and_draft(host: &dyn Caller) {
    call(
        host,
        METHOD_DRAWING_DEFINE_SHEET_FORMAT,
        json!({
            "name": "A4Grid",
            "size": "a4",
            "orientation": "landscape",
            "hZones": 4,
            "vZones": 2,
            "hLabelMode": "numeric",
            "vLabelMode": "alphabetical",
            "titleBlockLocation": "bottomRight"
        }),
    );
    let added = call(
        host,
        METHOD_DRAWING_ADD_SHEET_USING_FORMAT,
        json!({ "name": "DetailSheet", "format": "A4Grid" }),
    );
    assert_eq!(added["sheet"]["name"], "DetailSheet");
    assert_eq!(added["sheet"]["borderHZones"], 4);

    let draft = call(
        host,
        METHOD_DRAWING_VIEWS_ADD_DRAFT,
        json!({ "name": "DraftBox", "centerXmm": 120.0, "centerYmm": 100.0, "widthMm": 50.0, "heightMm": 30.0 }),
    );
    assert_eq!(draft["view"]["type"], "draft");
    assert_eq!(draft["view"]["visibleCount"], 4);

    let curves = call(
        host,
        METHOD_DRAWING_VIEWS_CURVES,
        json!({ "view": "DraftBox" }),
    );
    assert_eq!(curves["segments"].as_array().unwrap().len(), 4);

    // Add a real circular breakout boundary on `DraftBox` so arc-length, center-mark, and hole
    // handlers measure actual view geometry rather than placeholder defaults.
    call(
        host,
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
        json!({ "parentView": "DraftBox", "boundaryXmm": 125.0, "boundaryYmm": 100.0, "radiusMm": 6.0 }),
    );
}

fn verify_extended_dimensions(host: &dyn Caller) {
    let ang = call(
        host,
        METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR,
        json!({ "name": "DimAng", "viewName": "DraftBox", "x1": 140.0, "y1": 100.0, "x2": 120.0, "y2": 120.0 }),
    );
    assert_eq!(ang["dimension"]["type"], "angular");
    assert!((ang["dimension"]["valueDeg"].as_f64().unwrap() - 90.0).abs() < 1e-6);

    let arc = call(
        host,
        METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH,
        json!({ "name": "DimArc", "viewName": "DraftBox", "pickXmm": 135.0, "pickYmm": 100.0 }),
    );
    assert_eq!(arc["dimension"]["type"], "arcLength");

    let retr_list = call(
        host,
        METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE,
        json!({ "viewName": "DraftBox" }),
    );
    let items = retr_list["dimensions"].as_array().unwrap();
    assert!(items.iter().any(|d| d["name"] == "PlateWidth"));

    let retr = call(
        host,
        METHOD_DRAWING_DIMENSIONS_RETRIEVE,
        json!({ "viewName": "DraftBox", "names": ["PlateWidth", "PlateHeight"] }),
    );
    let created = retr["dimensions"].as_array().unwrap();
    assert_eq!(created.len(), 2);
    assert!(created.iter().all(|d| d["retrieved"] == true));
}

fn verify_markup_annotations(host: &dyn Caller) {
    let cog = call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_CO_G,
        json!({ "name": "CoG1", "viewName": "DraftBox" }),
    );
    assert_eq!(cog["annotation"]["kind"], "cog");

    let cm = call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS,
        json!({ "viewName": "DraftBox" }),
    );
    assert_eq!(cm["annotations"][0]["kind"], "centerMark");

    let bal = call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON,
        json!({ "name": "Bal1", "xmm": 160.0, "ymm": 130.0, "item": 1 }),
    );
    assert_eq!(bal["annotation"]["kind"], "balloon");
    assert_eq!(bal["annotation"]["curveCount"], 16);

    let ht = call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE,
        json!({ "name": "HT1", "viewName": "DraftBox", "xmm": 210.0, "ymm": 160.0 }),
    );
    assert_eq!(ht["annotation"]["kind"], "holeTable");

    let hn = call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES,
        json!({ "name": "HN1", "viewName": "DraftBox", "quantity": "perHole" }),
    );
    assert_eq!(hn["annotation"]["kind"], "holeNote");

    // The square corner of a box is not a chamfer.
    let square = call_err(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE,
        json!({ "name": "CH1", "viewName": "DraftBox", "edgeA": "e1", "edgeB": "e2" }),
    );
    assert!(square.contains("90.0°"), "{square}");

    let bn = call(
        host,
        METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE,
        json!({ "name": "BN1", "viewName": "DraftBox", "bendEdge": "b1" }),
    );
    assert_eq!(bn["annotation"]["kind"], "bendNote");
}

#[test]
fn workspace_host_extended_drawing_parity_round_trips_and_undoes() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = ExtDrawingGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");

    seed_parametric_part_and_drawing(&host);
    verify_sheet_formats_and_draft(&host);
    verify_extended_dimensions(&host);
    verify_markup_annotations(&host);

    // Undo and redo the last markup annotation (BendNote).
    // `sheet.annotations` holds both the 4 dimensions and the markup annotations.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    let anns_undone = call(&host, METHOD_DRAWING_ANNOTATIONS_LIST, json!({}));
    assert_eq!(anns_undone["annotations"].as_array().unwrap().len(), 9);
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    let anns_redone = call(&host, METHOD_DRAWING_ANNOTATIONS_LIST, json!({}));
    assert_eq!(anns_redone["annotations"].as_array().unwrap().len(), 10);

    // Save and reopen `.odd` to verify persistence of every newly wired entity.
    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "plate.odd" }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": "plate.odd" }),
    );

    let views = call(&host, METHOD_DRAWING_VIEWS_LIST, json!({}));
    assert_eq!(views["views"][0]["type"], "draft");
    let dims = call(&host, METHOD_DRAWING_DIMENSIONS_LIST, json!({}));
    assert_eq!(dims["dimensions"].as_array().unwrap().len(), 4);
    let anns = call(&host, METHOD_DRAWING_ANNOTATIONS_LIST, json!({}));
    assert_eq!(anns["annotations"].as_array().unwrap().len(), 10);
}

#[test]
fn workspace_host_extended_drawing_rejects_invalid_inputs_and_dxf() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = ExtDrawingGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "drawing", "name": "ErrDwg" }),
    );

    let dxf_err = call_err(&host, METHOD_DRAWING_EXPORT_DXF, json!({ "path": "   " }));
    assert!(
        dxf_err.contains("exportDXF") || dxf_err.contains("path"),
        "{dxf_err}"
    );

    let dxf_path = std::env::temp_dir().join(format!(
        "obk_ws_dxf_{}.dxf",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let dxf_ok = call(
        &host,
        METHOD_DRAWING_EXPORT_DXF,
        json!({ "path": dxf_path.to_string_lossy() }),
    );
    assert!(dxf_ok["entities"].as_u64().unwrap_or(0) >= 4);
    let content = std::fs::read_to_string(&dxf_path).expect("read exported DXF");
    assert!(content.contains("ENTITIES") && content.contains("EOF"));
    let _ = std::fs::remove_file(&dxf_path);

    let fmt = call_err(
        &host,
        METHOD_DRAWING_ADD_SHEET_USING_FORMAT,
        json!({ "name": "S2", "format": "UnknownFmt" }),
    );
    assert!(fmt.contains("UnknownFmt"), "{fmt}");

    let draft = call_err(
        &host,
        METHOD_DRAWING_VIEWS_ADD_DRAFT,
        json!({ "name": "D1", "centerXmm": 10.0, "centerYmm": 10.0, "widthMm": -5.0, "heightMm": 10.0 }),
    );
    assert!(draft.contains("positive finite"), "{draft}");

    let retr = call_err(
        &host,
        METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE,
        json!({ "viewName": "MissingView" }),
    );
    assert!(retr.contains("MissingView"), "{retr}");

    let bal = call_err(
        &host,
        METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON,
        json!({ "xmm": 10.0, "ymm": 10.0, "item": -1 }),
    );
    assert!(bal.contains("positive item"), "{bal}");
}
