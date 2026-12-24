// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for extended `drawing.*` wire endpoints in `oblikovati-drawing` (#4301).

use oblikovati_api::wire::*;
use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument, DrawingModels};
use oblikovati_foundation::{Dimension, Quantity};
use serde_json::{Value, json};
use std::f64::consts::TAU;

fn call(
    doc: &mut DrawingDocument,
    params: &[(String, Quantity)],
    method: &str,
    payload: Value,
) -> Value {
    let raw = payload.to_string();
    let reply = DrawingCommandSlice::dispatch_wire_with_params(
        doc,
        &DrawingModels::default(),
        params,
        method,
        &raw,
    )
    .unwrap_or_else(|err| panic!("{method} failed: {err}"));
    serde_json::from_str(&reply).expect("decode reply")
}

fn query(
    doc: &DrawingDocument,
    params: &[(String, Quantity)],
    method: &str,
    payload: Value,
) -> Value {
    let raw = payload.to_string();
    let reply = DrawingCommandSlice::dispatch_query_with_params(
        doc,
        &DrawingModels::default(),
        params,
        method,
        &raw,
    )
    .unwrap_or_else(|err| panic!("{method} query failed: {err}"));
    serde_json::from_str(&reply).expect("decode reply")
}

fn call_err(doc: &mut DrawingDocument, method: &str, payload: Value) -> String {
    let raw = payload.to_string();
    DrawingCommandSlice::dispatch_wire_with_params(
        doc,
        &DrawingModels::default(),
        &[],
        method,
        &raw,
    )
    .expect_err("expected named decline")
    .to_string()
}

fn temp_dxf_path(tag: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    std::env::temp_dir().join(format!("obk_drawing_{tag}_{nanos}.dxf"))
}

#[test]
fn sheet_formats_and_real_dxf_export_work_over_drawing_slice() {
    let mut doc = DrawingDocument::new();
    let listed = call(
        &mut doc,
        &[],
        METHOD_DRAWING_DEFINE_SHEET_FORMAT,
        json!({
            "name": "A3Zoned",
            "size": "a3",
            "orientation": "landscape",
            "hZones": 6,
            "vZones": 4,
            "hLabelMode": "numeric",
            "vLabelMode": "alphabetical",
            "titleBlockLocation": "bottomRight"
        }),
    );
    assert_eq!(listed["sheets"].as_array().unwrap().len(), 1);

    let added = call(
        &mut doc,
        &[],
        METHOD_DRAWING_ADD_SHEET_USING_FORMAT,
        json!({ "name": "SheetFormatted", "format": "A3Zoned" }),
    );
    assert_eq!(added["sheet"]["name"], "SheetFormatted");
    assert_eq!(added["sheet"]["size"], "a3");
    assert_eq!(added["sheet"]["hasBorder"], true);
    assert_eq!(added["sheet"]["hasTitleBlock"], true);
    assert_eq!(added["sheet"]["borderHZones"], 6);
    assert_eq!(added["sheet"]["borderVZones"], 4);

    let missing_fmt = call_err(
        &mut doc,
        METHOD_DRAWING_ADD_SHEET_USING_FORMAT,
        json!({ "name": "BadSheet", "format": "NoSuchFormat" }),
    );
    assert!(missing_fmt.contains("NoSuchFormat"), "{missing_fmt}");

    // The border, the zones, and the title block come from the format of the sheet.
    let frame_path = temp_dxf_path("frame");
    let frame = json!({ "path": frame_path.to_string_lossy() });
    let frame = query(&doc, &[], METHOD_DRAWING_EXPORT_DXF, frame);
    let _ = std::fs::remove_file(&frame_path);
    let frame = frame["entities"].as_i64().unwrap();
    assert!(frame > 4, "{frame}: the edge of the paper is only 4 lines");

    // Add a draft view + circular breakout sketch + dimension + note, then export real DXF.
    call(
        &mut doc,
        &[],
        METHOD_DRAWING_VIEWS_ADD_DRAFT,
        json!({ "name": "DraftDxf", "centerXmm": 120.0, "centerYmm": 100.0, "widthMm": 60.0, "heightMm": 40.0 }),
    );
    call(
        &mut doc,
        &[],
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
        json!({ "parentView": "DraftDxf", "boundaryXmm": 125.0, "boundaryYmm": 95.0, "radiusMm": 6.0 }),
    );
    call(
        &mut doc,
        &[],
        METHOD_DRAWING_DIMENSIONS_ADD_LINEAR,
        json!({ "name": "D1", "viewName": "DraftDxf", "type": "horizontal", "x1": 90.0, "y1": 80.0, "x2": 150.0, "y2": 80.0 }),
    );
    call(
        &mut doc,
        &[],
        METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
        json!({ "name": "N1", "xmm": 200.0, "ymm": 200.0, "text": "BREAK SHARP EDGES" }),
    );

    // Empty path must fail with offending value.
    let empty_err = DrawingCommandSlice::dispatch_query_with_params(
        &doc,
        &DrawingModels::default(),
        &[],
        METHOD_DRAWING_EXPORT_DXF,
        r#"{"path":"   "}"#,
    )
    .expect_err("expected empty path error")
    .to_string();
    assert!(empty_err.contains("non-empty DXF file path"), "{empty_err}");

    // Duplicate mutation dispatch must not exist; exportDXF is query-only.
    let dup_err = call_err(
        &mut doc,
        METHOD_DRAWING_EXPORT_DXF,
        json!({ "path": "x.dxf" }),
    );
    assert!(dup_err.contains("supported drawing.* method"), "{dup_err}");

    let out_path = temp_dxf_path("sheet");
    let res = query(
        &doc,
        &[],
        METHOD_DRAWING_EXPORT_DXF,
        json!({ "path": out_path.to_string_lossy(), "version": "R2010" }),
    );
    assert_eq!(res["path"], out_path.to_string_lossy().as_ref());
    // 4 draft lines + 1 circle + 1 view label + 1 note text = 7 entities, and the dimension:
    // 2 extension lines + 2 parts of its line + 2 arrows + 1 text = 7 entities.
    assert_eq!(res["entities"].as_i64().unwrap(), frame + 14);

    let dxf = std::fs::read_to_string(&out_path).expect("read exported DXF");
    let _ = std::fs::remove_file(&out_path);
    assert!(dxf.contains("0\nSECTION\n2\nHEADER\n"));
    assert!(dxf.contains("AC1024"));
    assert!(dxf.contains("0\nSECTION\n2\nENTITIES\n"));
    assert!(dxf.contains("0\nLINE\n8\nBORDER\n"));
    assert!(dxf.contains("0\nCIRCLE\n8\nVISIBLE\n"));
    assert!(dxf.contains("0\nTEXT\n8\nANNOTATIONS\n"));
    assert!(dxf.contains("BREAK SHARP EDGES"));
    assert!(dxf.ends_with("0\nENDSEC\n0\nEOF\n"));
}

#[test]
fn draft_view_and_extended_dimensions_round_trip() {
    let mut doc = DrawingDocument::new();
    let draft = call(
        &mut doc,
        &[],
        METHOD_DRAWING_VIEWS_ADD_DRAFT,
        json!({ "name": "Draft1", "centerXmm": 100.0, "centerYmm": 120.0, "widthMm": 60.0, "heightMm": 40.0 }),
    );
    assert_eq!(draft["view"]["type"], "draft");
    assert_eq!(draft["view"]["visibleCount"], 4);

    let curves = query(
        &doc,
        &[],
        METHOD_DRAWING_VIEWS_CURVES,
        json!({ "view": "Draft1" }),
    );
    assert_eq!(curves["segments"].as_array().unwrap().len(), 4);

    // 90° between right edge (x=130) and top edge (y=140).
    let ang = call(
        &mut doc,
        &[],
        METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR,
        json!({ "name": "Ang1", "viewName": "Draft1", "x1": 130.0, "y1": 120.0, "x2": 100.0, "y2": 140.0 }),
    );
    assert_eq!(ang["dimension"]["type"], "angular");
    assert!((ang["dimension"]["valueDeg"].as_f64().unwrap() - 90.0).abs() < 1e-6);
    assert_eq!(ang["dimension"]["text"], "90.00°");

    // Without any circular/arc curve, addArcLength must return a clear error with offending pick.
    let no_arc_err = call_err(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH,
        json!({ "name": "NoArc", "viewName": "Draft1", "pickXmm": 110.0, "pickYmm": 120.0 }),
    );
    assert!(no_arc_err.contains("110.0"), "{no_arc_err}");

    // Add a circular sketch (r=10 mm) via breakout and verify full circumference 2*pi*10.
    call(
        &mut doc,
        &[],
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
        json!({ "parentView": "Draft1", "boundaryXmm": 100.0, "boundaryYmm": 120.0, "radiusMm": 10.0 }),
    );
    let arc = call(
        &mut doc,
        &[],
        METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH,
        json!({ "name": "Arc1", "viewName": "Draft1", "pickXmm": 110.0, "pickYmm": 120.0 }),
    );
    assert_eq!(arc["dimension"]["type"], "arcLength");
    let expected_circ = TAU * 10.0;
    assert!((arc["dimension"]["valueMm"].as_f64().unwrap() - expected_circ).abs() < 1e-6);

    let params = vec![
        (
            "Width".to_owned(),
            Quantity {
                value: 4.0,
                dimension: Dimension::Length,
            },
        ),
        (
            "Height".to_owned(),
            Quantity {
                value: 3.0,
                dimension: Dimension::Length,
            },
        ),
        (
            "DraftAngle".to_owned(),
            Quantity {
                value: 15.0,
                dimension: Dimension::Angle,
            },
        ),
        (
            "Count".to_owned(),
            Quantity {
                value: 6.0,
                dimension: Dimension::Unitless,
            },
        ),
    ];
    let retr_list = query(
        &doc,
        &params,
        METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE,
        json!({ "viewName": "Draft1" }),
    );
    assert_eq!(retr_list["dimensions"].as_array().unwrap().len(), 2);

    let retr = call(
        &mut doc,
        &params,
        METHOD_DRAWING_DIMENSIONS_RETRIEVE,
        json!({ "viewName": "Draft1", "names": ["Width"], "offsetMm": 15.0 }),
    );
    let created = retr["dimensions"].as_array().unwrap();
    assert_eq!(created.len(), 1);
    assert_eq!(created[0]["retrieved"], true);
    assert_eq!(created[0]["retrievedFrom"], "Width");

    let bad_draft = call_err(
        &mut doc,
        METHOD_DRAWING_VIEWS_ADD_DRAFT,
        json!({ "name": "Bad", "centerXmm": 10.0, "centerYmm": 10.0, "widthMm": 0.0, "heightMm": 10.0 }),
    );
    assert!(bad_draft.contains("positive finite"), "{bad_draft}");
}

#[test]
fn markup_annotations_handle_valid_and_invalid_inputs() {
    let mut doc = DrawingDocument::new();
    call(
        &mut doc,
        &[],
        METHOD_DRAWING_VIEWS_ADD_DRAFT,
        json!({ "name": "Front", "centerXmm": 100.0, "centerYmm": 100.0, "widthMm": 50.0, "heightMm": 50.0 }),
    );
    // Add two distinct circles via breakouts (r=8 at (112,106) and r=4 at (90,96)).
    call(
        &mut doc,
        &[],
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
        json!({ "parentView": "Front", "boundaryXmm": 112.0, "boundaryYmm": 106.0, "radiusMm": 8.0 }),
    );
    call(
        &mut doc,
        &[],
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
        json!({ "parentView": "Front", "boundaryXmm": 90.0, "boundaryYmm": 96.0, "radiusMm": 4.0 }),
    );

    let cog = call(
        &mut doc,
        &[],
        METHOD_DRAWING_ANNOTATIONS_ADD_CO_G,
        json!({ "viewName": "Front" }),
    );
    assert_eq!(cog["annotation"]["kind"], "cog");
    assert_eq!(cog["annotation"]["curveCount"], 4);

    let cm = call(
        &mut doc,
        &[],
        METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS,
        json!({ "viewName": "Front" }),
    );
    assert_eq!(cm["annotations"].as_array().unwrap().len(), 2);
    assert_eq!(cm["annotations"][0]["kind"], "centerMark");

    let bal = call(
        &mut doc,
        &[],
        METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON,
        json!({ "name": "B1", "xmm": 130.0, "ymm": 130.0, "leaderXmm": 110.0, "leaderYmm": 110.0, "item": 3 }),
    );
    assert_eq!(bal["annotation"]["kind"], "balloon");
    assert_eq!(bal["annotation"]["tag"], "3");
    assert_eq!(bal["annotation"]["curveCount"], 17);

    let ht = call(
        &mut doc,
        &[],
        METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE,
        json!({ "viewName": "Front", "xmm": 200.0, "ymm": 180.0 }),
    );
    assert_eq!(ht["annotation"]["kind"], "holeTable");
    assert_eq!(ht["annotation"]["rowCount"], 2);
    assert!(ht["annotation"]["tag"].as_str().unwrap().contains("Ø16.00"));

    let hn = call(
        &mut doc,
        &[],
        METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES,
        json!({ "viewName": "Front", "quantity": "combined" }),
    );
    assert_eq!(hn["annotation"]["kind"], "holeNote");
    assert_eq!(hn["annotation"]["tag"], "2x Ø16.00");

    let ch = call(
        &mut doc,
        &[],
        METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE,
        json!({ "viewName": "Front", "edgeA": "e1", "edgeB": "e2" }),
    );
    assert_eq!(ch["annotation"]["kind"], "chamferNote");
    assert_eq!(ch["annotation"]["tag"], "50.00 x 90.0°");

    let bn = call(
        &mut doc,
        &[],
        METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE,
        json!({ "viewName": "Front", "bendEdge": "b1" }),
    );
    assert_eq!(bn["annotation"]["kind"], "bendNote");
    assert!(bn["annotation"]["tag"].as_str().unwrap().contains("R8.00"));

    assert!(
        call_err(
            &mut doc,
            METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON,
            json!({ "xmm": 10.0, "ymm": 10.0, "item": 0 })
        )
        .contains("positive item")
    );
    assert!(
        call_err(
            &mut doc,
            METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES,
            json!({ "viewName": "Front", "quantity": "bogus" })
        )
        .contains("perHole|combined")
    );
    let ch_err = call_err(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE,
        json!({ "viewName": "Front", "edgeA": "e1", "edgeB": "" }),
    );
    assert!(
        ch_err.contains("edgeA=\"e1\"") && ch_err.contains("edgeB=\"\""),
        "{ch_err}"
    );
    let bn_err = call_err(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE,
        json!({ "viewName": "Front", "bendEdge": "" }),
    );
    assert!(
        bn_err.contains("bendEdge") && bn_err.contains("\"\""),
        "{bn_err}"
    );
}
