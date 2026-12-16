// SPDX-License-Identifier: GPL-2.0-only
//! Coverage tests for all 14 Wave 8D-4 drawing parity wire methods (#4308).

use crate::{DrawingCommandSlice, DrawingDocument};
use oblikovati_api::wire::*;
use oblikovati_foundation::DocumentId;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::json;

fn call_wire<Req: Serialize, Res: DeserializeOwned>(
    doc: &mut DrawingDocument,
    method: &str,
    args: &Req,
) -> Res {
    let req = serde_json::to_string(args).expect("encode");
    let raw = DrawingCommandSlice::dispatch_wire(doc, None, method, &req)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_str(&raw).expect("decode")
}

#[test]
fn drawing_parity_14_methods_and_declines_round_trip() {
    let mut doc = DrawingDocument::with_id(DocumentId::new(1).unwrap(), "SheetParity");

    // 1. Sheet formats (defineSheetFormat + addSheetUsingFormat).
    let sheets: ListSheetsResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DEFINE_SHEET_FORMAT,
        &DefineSheetFormatArgs {
            name: "A3-Custom".into(),
            size: "a3".into(),
            orientation: "landscape".into(),
            width_mm: 420.0,
            height_mm: 297.0,
            h_zones: 8,
            v_zones: 4,
            h_label_mode: "numeric".into(),
            v_label_mode: "alphabetical".into(),
            title_block_location: "bottomRight".into(),
        },
    );
    assert_eq!(sheets.sheets.unwrap().len(), 1);
    let added: SheetResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ADD_SHEET_USING_FORMAT,
        &AddSheetUsingFormatArgs {
            name: "FormatSheet".into(),
            format: "A3-Custom".into(),
        },
    );
    assert_eq!(added.sheet.name, "FormatSheet");

    // 2. Draft view + decline on non-positive size.
    assert!(
        DrawingCommandSlice::dispatch_wire(
            &mut doc,
            None,
            METHOD_DRAWING_VIEWS_ADD_DRAFT,
            r#"{"name":"Bad","centerXMm":50,"centerYMm":50,"widthMm":0,"heightMm":20}"#,
        )
        .is_err()
    );
    let draft: ViewResult = call_wire(
        &mut doc,
        METHOD_DRAWING_VIEWS_ADD_DRAFT,
        &AddDraftViewArgs {
            name: "Draft1".into(),
            center_xmm: 100.0,
            center_ymm: 100.0,
            width_mm: 60.0,
            height_mm: 40.0,
        },
    );
    assert_eq!(draft.view.name, "Draft1");
    assert_eq!(draft.view.visible_count, 4);
    let _: ViewResult = call_wire(
        &mut doc,
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
        &json!({ "parentView": "Draft1", "boundaryXmm": 100.0, "boundaryYmm": 100.0, "radiusMm": 5.0 }),
    );

    // 3. Angular, arc length, listRetrievable, and retrieve dimensions.
    let ang: DimensionResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR,
        &AddAngularDimensionArgs {
            view_name: "Draft1".into(),
            name: "ANG1".into(),
            x1: 120.0,
            y1: 100.0,
            x2: 100.0,
            y2: 120.0,
        },
    );
    assert!((ang.dimension.value_deg - 90.0).abs() < 1e-6);

    let arc: DimensionResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH,
        &AddArcLengthDimensionArgs {
            view_name: "Draft1".into(),
            name: "ARC1".into(),
            pick_xmm: 110.0,
            pick_ymm: 100.0,
        },
    );
    assert!(arc.dimension.value_mm > 15.0);

    let retrievable_raw = DrawingCommandSlice::dispatch_query(
        &doc,
        None,
        METHOD_DRAWING_DIMENSIONS_LIST_RETRIEVABLE,
        r#"{"viewName":"Draft1"}"#,
    )
    .unwrap();
    let retrievable: RetrievableDimensionsResult = serde_json::from_str(&retrievable_raw).unwrap();
    assert_eq!(retrievable.dimensions.unwrap().len(), 2);

    let retrieved: RetrievedDimensionsResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_RETRIEVE,
        &RetrieveDimensionsArgs {
            view_name: "Draft1".into(),
            names: Some(vec!["Width".into()]),
            offset_mm: 15.0,
        },
    );
    assert_eq!(retrieved.dimensions.unwrap().len(), 1);

    // 4. All 7 extended annotations + declines.
    let cog: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_CO_G,
        &AddCoGMarkerArgs {
            view_name: "Draft1".into(),
            name: String::new(),
        },
    );
    assert_eq!(cog.annotation.curve_count, 4);

    let cm: CenterMarksResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_CENTER_MARKS,
        &AddCenterMarksArgs {
            view_name: "Draft1".into(),
        },
    );
    assert_eq!(cm.annotations.unwrap().len(), 1);

    assert!(
        DrawingCommandSlice::dispatch_wire(
            &mut doc,
            None,
            METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON,
            r#"{"item":0,"xMm":10,"yMm":10}"#,
        )
        .is_err()
    );
    let bal: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_BALLOON,
        &AddBalloonArgs {
            name: String::new(),
            item: 1,
            xmm: 50.0,
            ymm: 60.0,
            leader_xmm: 40.0,
            leader_ymm: 50.0,
        },
    );
    assert_eq!(bal.annotation.curve_count, 17);

    let ht: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_TABLE,
        &AddHoleTableArgs {
            view_name: "Draft1".into(),
            name: String::new(),
            xmm: 180.0,
            ymm: 80.0,
        },
    );
    assert_eq!(ht.annotation.row_count, 1);

    assert!(
        DrawingCommandSlice::dispatch_wire(
            &mut doc,
            None,
            METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES,
            r#"{"viewName":"Draft1","quantity":"invalid"}"#,
        )
        .is_err()
    );
    let hn: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_HOLE_NOTES,
        &AddHoleNotesArgs {
            view_name: "Draft1".into(),
            name: String::new(),
            quantity: "combined".into(),
            format: String::new(),
        },
    );
    assert_eq!(hn.annotation.tag, "Ø10.00");

    assert!(
        DrawingCommandSlice::dispatch_wire(
            &mut doc,
            None,
            METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE,
            r#"{"viewName":"Draft1","edgeA":"","edgeB":"e2"}"#,
        )
        .is_err()
    );
    let ch: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE,
        &AddChamferNoteArgs {
            view_name: "Draft1".into(),
            name: String::new(),
            edge_a: "e1".into(),
            edge_b: "e2".into(),
        },
    );
    assert_eq!(ch.annotation.tag, "40.00 x 90.0°");

    assert!(
        DrawingCommandSlice::dispatch_wire(
            &mut doc,
            None,
            METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE,
            r#"{"viewName":"Draft1","bendEdge":""}"#,
        )
        .is_err()
    );
    let bn: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_BEND_NOTE,
        &AddBendNoteArgs {
            view_name: "Draft1".into(),
            name: String::new(),
            bend_edge: "b1".into(),
        },
    );
    assert!(bn.annotation.tag.contains("UP"), "{}", bn.annotation.tag);

    let _ = json!({});
}

#[test]
fn drawing_wire_dimensions_views_and_annotations_ext_round_trip() {
    let mut doc = DrawingDocument::with_id(DocumentId::new(2).unwrap(), "WireExt");
    doc.set_model_reference("part-1.opt").unwrap();
    let base: ViewResult = call_wire(
        &mut doc,
        METHOD_DRAWING_VIEWS_ADD_BASE,
        &json!({"name": "Base1", "orientation": "front", "scale": 1.0, "centerXMm": 100.0, "centerYMm": 100.0}),
    );
    assert_eq!(base.view.name, "Base1");

    // Extended views: auxiliary, break, breakout, crop/removeCrop, slice, align, setDisplay, curves.
    let _: ViewResult = call_wire(
        &mut doc,
        METHOD_DRAWING_VIEWS_ADD_AUXILIARY,
        &json!({"parentView": "Base1", "name": "Aux1", "foldAngleDeg": 30.0, "centerXMm": 180.0, "centerYMm": 100.0}),
    );
    let _: ViewResult = call_wire(
        &mut doc,
        METHOD_DRAWING_VIEWS_ADD_BREAK,
        &json!({"parentView": "Base1", "orientation": "horizontal", "gapStartMm": 90.0, "gapEndMm": 110.0}),
    );
    let _: ViewResult = call_wire(
        &mut doc,
        METHOD_DRAWING_VIEWS_ADD_BREAKOUT,
        &json!({"parentView": "Base1", "boundaryXMm": 100.0, "boundaryYMm": 100.0, "radiusMm": 12.0}),
    );
    let _: ListDrawingViewsResult = call_wire(
        &mut doc,
        METHOD_DRAWING_VIEWS_ADD_CROP,
        &json!({"view": "Base1", "shape": "rectangle", "x0": 80.0, "y0": 80.0, "x1": 120.0, "y1": 120.0}),
    );
    let _: ListDrawingViewsResult = call_wire(
        &mut doc,
        METHOD_DRAWING_VIEWS_REMOVE_CROP,
        &json!({"view": "Base1"}),
    );
    let _: ViewResult = call_wire(
        &mut doc,
        METHOD_DRAWING_VIEWS_ADD_SLICE,
        &json!({"parentView": "Base1", "name": "Slice1", "x1": 80.0, "y1": 100.0, "x2": 120.0, "y2": 100.0}),
    );
    let _: ListDrawingViewsResult = call_wire(
        &mut doc,
        METHOD_DRAWING_VIEWS_ALIGN,
        &json!({"name": "Aux1", "anchorView": "Base1", "alignment": "horizontal"}),
    );
    let _: ListDrawingViewsResult = call_wire(
        &mut doc,
        METHOD_DRAWING_VIEWS_SET_DISPLAY,
        &json!({"name": "Base1", "displayTangentEdges": true}),
    );
    let _ = DrawingCommandSlice::dispatch_query(
        &doc,
        None,
        METHOD_DRAWING_VIEWS_CURVES,
        r#"{"view":"Base1"}"#,
    )
    .unwrap();

    // Dimensions: linear, radial, baseline, chain, ordinate, list, tolerance, inspection, textStyle, delete.
    let lin: DimensionResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_ADD_LINEAR,
        &json!({"viewName": "Base1", "type": "horizontal", "x1": 90.0, "y1": 100.0, "x2": 110.0, "y2": 100.0}),
    );
    let _: DimensionResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_ADD_RADIAL,
        &json!({"viewName": "Base1", "pickXMm": 115.0, "pickYMm": 100.0}),
    );
    let _: DimensionSetResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_ADD_BASELINE,
        &json!({"viewName": "Base1", "type": "horizontal", "points": [[80.0, 90.0], [100.0, 90.0], [120.0, 90.0]]}),
    );
    let _: DimensionSetResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_ADD_CHAIN,
        &json!({"viewName": "Base1", "type": "horizontal", "points": [[80.0, 80.0], [100.0, 80.0], [120.0, 80.0]]}),
    );
    let _: DimensionSetResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE,
        &json!({"viewName": "Base1", "axis": "horizontal", "datum": [80.0, 70.0], "points": [[95.0, 70.0], [115.0, 70.0]]}),
    );
    let _: ListDrawingDimensionsResult =
        call_wire(&mut doc, METHOD_DRAWING_DIMENSIONS_LIST, &json!({}));
    let _: DimensionResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_SET_TOLERANCE,
        &json!({"name": lin.dimension.name, "tolerance": {"type": 1, "plus": 0.1, "minus": 0.1, "precision": 2}}),
    );
    let _: DimensionResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_SET_INSPECTION,
        &json!({"name": lin.dimension.name, "inspection": {"label": "A", "rate": "100%", "shape": 1}}),
    );
    let _: DimensionResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_SET_TEXT_STYLE,
        &json!({"name": lin.dimension.name, "prefix": "TYP ", "suffix": " mm"}),
    );
    let _: ListDrawingDimensionsResult = call_wire(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_DELETE,
        &json!({"name": lin.dimension.name}),
    );

    // Annotations ext + sketches + titleBlockFields.
    let _ =
        DrawingCommandSlice::dispatch_query(&doc, None, METHOD_DRAWING_TITLE_BLOCK_FIELDS, "{}")
            .unwrap();
    let _: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE,
        &json!({"name": "T1", "xMm": 20.0, "yMm": 20.0, "headers": ["A", "B"], "rows": [["1", "2"]]}),
    );
    let _: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_PARTS_LIST,
        &json!({"xMm": 20.0, "yMm": 60.0}),
    );
    let _: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_REV_TABLE,
        &json!({"xMm": 200.0, "yMm": 200.0, "rows": [{"revision": "A", "date": "2026-01-01", "description": "Initial"}]}),
    );
    let _: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_REV_TAG,
        &json!({"revision": "A", "xMm": 150.0, "yMm": 150.0}),
    );
    let _: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_REVISION_CLOUD,
        &json!({"xMm": 40.0, "yMm": 40.0, "widthMm": 20.0, "heightMm": 20.0, "tag": "R1"}),
    );
    let _: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_DATUM,
        &json!({"letter": "A", "xMm": 130.0, "yMm": 110.0}),
    );
    let _: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_FCF,
        &json!({"characteristic": "flatness", "tolerance": "0.05", "xMm": 140.0, "yMm": 120.0}),
    );
    let _: AnnotationResult = call_wire(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_SURFACE_TEXT,
        &json!({"roughness": "Ra 1.6", "xMm": 145.0, "yMm": 130.0}),
    );
    let sk: DrawingSketchResult = call_wire(
        &mut doc,
        METHOD_DRAWING_SKETCHES_ADD,
        &json!({"name": "DS1"}),
    );
    let _: DrawingSketchResult = call_wire(
        &mut doc,
        METHOD_DRAWING_SKETCHES_ADD_ENTITY,
        &json!({"sketchName": sk.sketch.name, "kind": "line", "points": [[10.0, 10.0], [30.0, 10.0]]}),
    );
    let _: DrawingSketchResult = call_wire(
        &mut doc,
        METHOD_DRAWING_SKETCHES_ADD_HATCH,
        &json!({"sketchName": sk.sketch.name, "xMm": 10.0, "yMm": 10.0, "widthMm": 10.0, "heightMm": 10.0, "pattern": "ansi31", "scaleMm": 2.0}),
    );
    let _ = DrawingCommandSlice::dispatch_query(&doc, None, METHOD_DRAWING_SKETCHES_LIST, "{}")
        .unwrap();
}
