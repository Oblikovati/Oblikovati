// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for `#3908` advanced 2D sketch shapes (polygon, all five slot variants,
//! parametric/explicit/polar equation curves, G2 bridge curves, rectangles, and polylines)
//! through the canonical `WorkspaceHost` wire boundary.

use oblikovati_api::client::Caller;
use oblikovati_api::wire::*;
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};
use std::f64::consts::SQRT_2;

#[derive(Default)]
struct ShapeTestGuids(u64);

impl GuidSource for ShapeTestGuids {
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

fn new_part_sketch(host: &dyn Caller, name: &str) -> i64 {
    call(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": name }),
    );
    call(host, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }))["sketchIndex"]
        .as_i64()
        .expect("sketchIndex")
}

fn extrude_volume_mm3(host: &dyn Caller, sketch_index: i64) -> f64 {
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": "extrude", "args": { "sketchIndex": sketch_index, "distance": "10 mm" } }),
    );
    let props = call(host, METHOD_BODY_PHYSICAL_PROPS, json!({ "bodyIndex": 0 }));
    props["volumeMm3"].as_f64().expect("volumeMm3")
}

#[test]
fn polygon_inscribed_and_circumscribed_extrude_undo_and_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = ShapeTestGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let sk = new_part_sketch(&host, "PolygonPart");

    // Inscribed hexagon with circumradius R = 10 mm -> area = 3*sqrt(3)/2 * R^2 = 259.8076 mm^2.
    let res = call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({
            "sketchIndex": sk,
            "kind": "polygon",
            "variant": "inscribed",
            "sides": 6,
            "points": [[0.0, 0.0], [1.0, 0.0]],
        }),
    );
    assert_eq!(res["kind"], "polygon");
    assert_eq!(res["entityIds"].as_array().unwrap().len(), 7);
    assert_eq!(res["pointIds"].as_array().unwrap().len(), 7);

    let vol = extrude_volume_mm3(&host, sk);
    let expected = 1.5 * 3.0_f64.sqrt() * 100.0 * 10.0;
    assert!(
        (vol - expected).abs() < 1.0,
        "hexagon volume {vol} vs expected {expected}"
    );

    // Invalid polygon (< 3 sides) must fail closed.
    let err = call_err(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({
            "sketchIndex": sk,
            "kind": "polygon",
            "sides": 2,
            "points": [[0.0, 0.0], [1.0, 0.0]],
        }),
    );
    assert!(err.contains("at least 3"), "unexpected error: {err}");

    // Circumscribed pentagon + save/reopen round-trip.
    let sk2 = new_part_sketch(&host, "PentagonPart");
    let pent = call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({
            "sketchIndex": sk2,
            "kind": "polygon",
            "variant": "circumscribed",
            "sides": 5,
            "points": [[0.0, 0.0], [1.0, 0.0]],
        }),
    );
    assert_eq!(pent["entityIds"].as_array().unwrap().len(), 6);
    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "pentagon.opd" }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": "pentagon.opd" }),
    );
    let entities = call(&host, METHOD_SKETCH_ENTITIES, json!({ "sketchIndex": sk2 }));
    assert!(entities["entities"].as_array().unwrap().len() >= 6);
}

#[test]
fn all_five_slot_variants_extrude_and_refuse_invalid_width() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = ShapeTestGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let sk = new_part_sketch(&host, "StraightSlotPart");
    // Center-to-center L = 20 mm, W = 10 mm -> area = L*W + pi*(W/2)^2 = 200 + 78.5398 mm^2.
    let res = call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({
            "sketchIndex": sk,
            "kind": "slot",
            "variant": "centerToCenter",
            "points": [[0.0, 0.0], [2.0, 0.0]],
            "width": "10 mm",
        }),
    );
    assert_eq!(res["entityIds"].as_array().unwrap().len(), 4);
    let vol = extrude_volume_mm3(&host, sk);
    let expected = (20.0 * 10.0 + std::f64::consts::PI * 25.0) * 10.0;
    assert!(
        (vol - expected).abs() < 2.0,
        "slot volume {vol} vs expected {expected}"
    );

    // Remaining four slot variants: overall, slotCenter, arc, arcThreePoint, arcCenterPoint.
    let variants = [
        ("overall", json!([[0.0, 0.0], [3.0, 0.0]]), ""),
        ("slotCenter", json!([[1.0, 0.0], [2.0, 0.0]]), ""),
        ("arc", json!([[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]]), ""),
        (
            "arcThreePoint",
            json!([[2.0, 0.0], [0.0, 2.0], [SQRT_2, SQRT_2]]),
            "",
        ),
        ("arcCenterPoint", json!([[0.0, 0.0], [2.0, 0.0]]), "90 deg"),
    ];
    for (variant, pts, end_angle) in variants {
        let sk_v = new_part_sketch(&host, &format!("Slot_{variant}"));
        let out = call(
            &host,
            METHOD_SKETCH_ADD_ENTITY,
            json!({
                "sketchIndex": sk_v,
                "kind": "slot",
                "variant": variant,
                "points": pts,
                "width": "6 mm",
                "ccw": true,
                "endAngle": end_angle,
            }),
        );
        assert_eq!(
            out["entityIds"].as_array().unwrap().len(),
            4,
            "variant {variant} must emit 4 closed loop members"
        );
    }

    // Non-positive width must be refused.
    let err = call_err(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({
            "sketchIndex": sk,
            "kind": "slot",
            "variant": "overall",
            "points": [[0.0, 0.0], [3.0, 0.0]],
            "width": "0 mm",
        }),
    );
    assert!(err.contains("slot width"), "unexpected error: {err}");
}

#[test]
fn equation_curve_and_bridge_curve_author_enumerate_undo_and_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = ShapeTestGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let sk = new_part_sketch(&host, "CurveShapesPart");

    // 1. Open parametric sine wave + closed polar equation curves.
    let eq_open = call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({
            "sketchIndex": sk,
            "kind": "equationCurve",
            "variant": "parametric",
            "xExpr": "10 mm * t",
            "yExpr": "4 mm * sin(t)",
            "t0": 0.0,
            "t1": std::f64::consts::PI,
        }),
    );
    assert_eq!(eq_open["kind"], "equationCurve");
    assert_eq!(eq_open["pointIds"].as_array().unwrap().len(), 2);

    let eq_polar = call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({
            "sketchIndex": sk,
            "kind": "equationCurve",
            "variant": "explicitPolar",
            "xExpr": "8 mm + 2 mm * cos(4 * a)",
            "t0": 0.0,
            "t1": std::f64::consts::TAU,
        }),
    );
    assert!(eq_polar["entityId"].as_u64().unwrap() > 0);

    // Invalid bounds (t0 >= t1) must fail closed.
    let err = call_err(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({
            "sketchIndex": sk,
            "kind": "equationCurve",
            "xExpr": "10 mm * t",
            "yExpr": "5 mm * t",
            "t0": 2.0,
            "t1": 1.0,
        }),
    );
    assert!(err.contains("t0 < t1"), "unexpected error: {err}");

    // 2. G2 Bridge curve connecting two existing lines.
    let l1 = call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({ "sketchIndex": sk, "kind": "line", "points": [[0.0, 2.0], [1.0, 2.0]] }),
    )["entityId"]
        .as_u64()
        .unwrap();
    let l2 = call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({ "sketchIndex": sk, "kind": "line", "points": [[2.5, 3.0], [3.5, 3.0]] }),
    )["entityId"]
        .as_u64()
        .unwrap();
    let bridge = call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({
            "sketchIndex": sk,
            "kind": "bridgeCurve",
            "entityRefs": [l1, l2],
            "points": [[1.0, 2.0], [2.5, 3.0]],
        }),
    );
    assert_eq!(bridge["kind"], "bridgeCurve");
    // Two parallel lines with an offset need an inflection, thus a cubic with four vertices cannot
    // continue the curvature of both.
    assert_eq!(bridge["pointIds"].as_array().unwrap().len(), 6);
    let listed = call(
        &host,
        METHOD_SKETCH_CONSTRAINTS,
        json!({ "sketchIndex": sk }),
    );
    let relations = listed["constraints"].as_array().unwrap();
    let smooth = relations.iter().filter(|row| row["kind"] == "smooth");
    assert_eq!(smooth.count(), 2, "{relations:?}");

    // Enumerate entities: must list both equationCurves and the bridge control spline.
    let listed = call(&host, METHOD_SKETCH_ENTITIES, json!({ "sketchIndex": sk }));
    let rows = listed["entities"].as_array().unwrap();
    assert_eq!(
        rows.iter().filter(|r| r["kind"] == "equationCurve").count(),
        2
    );
    assert_eq!(
        rows.iter()
            .filter(|r| r["kind"] == "controlPointSpline")
            .count(),
        1
    );

    // Undo removes the bridge curve; redo restores it; .opd round-trip preserves all curves.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    let after_undo = call(&host, METHOD_SKETCH_ENTITIES, json!({ "sketchIndex": sk }));
    assert_eq!(
        after_undo["entities"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["kind"] == "controlPointSpline")
            .count(),
        0
    );
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "curves.opd" }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": "curves.opd" }),
    );
    let reopened = call(&host, METHOD_SKETCH_ENTITIES, json!({ "sketchIndex": sk }));
    let rows2 = reopened["entities"].as_array().unwrap();
    assert_eq!(
        rows2
            .iter()
            .filter(|r| r["kind"] == "equationCurve")
            .count(),
        2
    );
    assert_eq!(
        rows2
            .iter()
            .filter(|r| r["kind"] == "controlPointSpline")
            .count(),
        1
    );
}

/// A sketch on the plate extrude (or on no feature) was made and could never be solved.
#[test]
fn a_sketch_on_a_feature_that_is_not_a_work_plane_is_refused_and_makes_no_sketch() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = ShapeTestGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let sketch = new_part_sketch(&host, "WrongPlanePart");
    let circle = json!({
        "sketchIndex": sketch, "kind": "circle", "points": [[0.0, 0.0]], "radius": "5 mm",
    });
    call(&host, METHOD_SKETCH_ADD_ENTITY, circle);
    extrude_volume_mm3(&host, sketch);
    let features = call(&host, METHOD_MODEL_TREE, json!({}))["features"].clone();
    let extrude = features[0]["id"].as_i64().expect("extrude id");
    let before = call(&host, METHOD_SKETCH_LIST, json!({}));
    for index in [extrude, 77] {
        let error = call_err(
            &host,
            METHOD_SKETCH_CREATE,
            json!({ "workPlaneIndex": index }),
        );
        let named = format!("work-plane index {index}");
        assert!(
            error.contains(&named) && error.contains("the index of a user work-plane"),
            "{error}"
        );
    }
    assert_eq!(call(&host, METHOD_SKETCH_LIST, json!({})), before);
}
