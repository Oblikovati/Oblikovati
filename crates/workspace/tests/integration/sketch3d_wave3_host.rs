// SPDX-License-Identifier: GPL-2.0-only
//! Wave 3 (`#4303`) WorkspaceHost integration tests covering all 27 canonical
//! `sketch3d.*` wire methods, undo/redo, and error validation.

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct Sketch3dGuids(u64);

impl GuidSource for Sketch3dGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("88880000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call_json(host: &dyn Caller, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode");
    let reply = host
        .call(method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

#[test]
fn wave3_sketch3d_all_27_wire_methods_and_undo_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = Sketch3dGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    let _ = call_json(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "Sketch3dPart" }),
    );
    let idx = call_json(
        &host,
        METHOD_SKETCH3_D_CREATE,
        json!({ "name": "SpatialCurve1" }),
    )["sketchIndex"]
        .as_i64()
        .expect("sketchIndex");
    assert_eq!(idx, 0);

    assert_eq!(
        call_json(&host, METHOD_SKETCH3_D_LIST, json!({}))["sketches"]
            .as_array()
            .map_or(0, Vec::len),
        1
    );
    assert_eq!(
        call_json(&host, METHOD_SKETCH3_D_GET, json!({ "sketchIndex": idx }))["name"].as_str(),
        Some("SpatialCurve1")
    );
    let _ = call_json(&host, METHOD_SKETCH3_D_EDIT, json!({ "sketchIndex": idx }));
    let updated = call_json(
        &host,
        METHOD_SKETCH3_D_SET_PROPERTY,
        json!({ "sketchIndex": idx, "property": "visible", "value": "false" }),
    );
    assert_eq!(updated["visible"].as_bool(), Some(false));

    let sk2d = call_json(&host, METHOD_SKETCH_CREATE, json!({ "plane": "XY" }))["sketchIndex"]
        .as_i64()
        .expect("2d sketchIndex");
    let _ = call_json(
        &host,
        METHOD_SKETCH_RECTANGLE,
        json!({ "sketchIndex": sk2d, "width": "10 mm", "height": "8 mm" }),
    );

    let e1 = call_json(
        &host,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": idx,
            "kind": "line",
            "points": [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
            "construction": false
        }),
    )["entityId"]
        .as_u64()
        .expect("e1");
    let e2 = call_json(
        &host,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": idx,
            "kind": "helix",
            "points": [[0.0, 0.0, 0.0]],
            "axis": [0.0, 0.0, 1.0],
            "radius": "5 mm",
            "pitch": "2 mm",
            "revolutions": 2.0,
            "construction": false
        }),
    )["entityId"]
        .as_u64()
        .expect("e2");
    let e3 = call_json(
        &host,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": idx,
            "kind": "spline",
            "points": [[0.0, 0.0, 0.0], [5.0, 5.0, 2.0], [10.0, 0.0, 4.0]],
            "construction": false
        }),
    )["entityId"]
        .as_u64()
        .expect("e3");

    let _ = call_json(
        &host,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({
            "sketchIndex": idx,
            "kind": "onFace",
            "faceRefs": ["XY"],
            "uv": [0.0, 0.0, 5.0, 5.0]
        }),
    );
    let _ = call_json(
        &host,
        METHOD_SKETCH3_D_EDIT_HELIX,
        json!({ "sketchIndex": idx, "entity": e2, "pitch": "3 mm", "revolutions": 3.0 }),
    );
    let _ = call_json(
        &host,
        METHOD_SKETCH3_D_INCLUDE,
        json!({ "sketchIndex": idx, "refs": ["edge:1"] }),
    );
    let _ = call_json(
        &host,
        METHOD_SKETCH3_D_INCLUDE_SKETCH,
        json!({ "sketchIndex": idx, "sourceSketchIndex": 0 }),
    );
    let handle = call_json(
        &host,
        METHOD_SKETCH3_D_SET_SPLINE_HANDLE,
        json!({ "sketchIndex": idx, "spline": e3, "fitPointIndex": 0, "active": true, "tangent": [1.0, 0.0, 0.0], "weight": 1.5 }),
    );
    assert!(handle["handleId"].as_u64().unwrap_or(0) > 0);
    assert!(
        call_json(
            &host,
            METHOD_SKETCH3_D_ENTITIES,
            json!({ "sketchIndex": idx })
        )["entities"]
            .as_array()
            .map_or(0, Vec::len)
            >= 6
    );

    let c0 = call_json(
        &host,
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        json!({ "sketchIndex": idx, "kind": "parallelToXAxis", "entities": [e1] }),
    )["index"]
        .as_i64()
        .expect("constraintIndex");
    assert_eq!(
        call_json(
            &host,
            METHOD_SKETCH3_D_CONSTRAINTS,
            json!({ "sketchIndex": idx })
        )["constraints"]
            .as_array()
            .map_or(0, Vec::len),
        1
    );
    let _ = call_json(
        &host,
        METHOD_SKETCH3_D_DELETE_CONSTRAINT,
        json!({ "sketchIndex": idx, "constraintIndex": c0 }),
    );

    let d0 = call_json(
        &host,
        METHOD_SKETCH3_D_ADD_DIMENSION,
        json!({ "sketchIndex": idx, "kind": "lineLength", "entities": [e1], "expression": "25 mm" }),
    )["index"]
        .as_i64()
        .expect("dimIndex");
    let _ = call_json(
        &host,
        METHOD_SKETCH3_D_DRIVE_DIMENSION,
        json!({ "sketchIndex": idx, "dimensionIndex": d0, "expression": "40 mm" }),
    );
    assert_eq!(
        call_json(
            &host,
            METHOD_SKETCH3_D_DIMENSIONS,
            json!({ "sketchIndex": idx })
        )["dimensions"]
            .as_array()
            .map_or(0, Vec::len),
        1
    );

    let _ = call_json(
        &host,
        METHOD_SKETCH3_D_TRANSFORM,
        json!({ "sketchIndex": idx, "op": "copy", "entities": [e1], "vector": [1.0, 0.0, 0.0] }),
    );
    for (p0, p1) in [
        ([0.0, 20.0, 0.0], [10.0, 20.0, 0.0]),
        ([10.0, 20.0, 0.0], [10.0, 30.0, 0.0]),
        ([10.0, 30.0, 0.0], [0.0, 20.0, 0.0]),
    ] {
        let _ = call_json(
            &host,
            METHOD_SKETCH3_D_ADD_ENTITY,
            json!({ "sketchIndex": idx, "kind": "line", "points": [p0, p1], "construction": false }),
        );
    }
    let _ = call_json(&host, METHOD_SKETCH3_D_SOLVE, json!({ "sketchIndex": idx }));
    let _ = call_json(
        &host,
        METHOD_SKETCH3_D_CONSTRAINT_STATUS,
        json!({ "sketchIndex": idx }),
    );
    let _ = call_json(&host, METHOD_SKETCH3_D_PATHS, json!({ "sketchIndex": idx }));
    let _ = call_json(
        &host,
        METHOD_SKETCH3_D_PROFILES,
        json!({ "sketchIndex": idx }),
    );
    let _ = call_json(
        &host,
        METHOD_SKETCH3_D_REGION_PROPERTIES,
        json!({ "sketchIndex": idx }),
    );
    let rk = call_json(
        &host,
        METHOD_SKETCH3_D_REFERENCE_KEY,
        json!({ "sketchIndex": idx }),
    );
    assert!(
        rk["referenceKey"]
            .as_str()
            .is_some_and(|s| s.contains("sketch3d"))
    );
    let _ = call_json(
        &host,
        METHOD_SKETCH3_D_EXIT_EDIT,
        json!({ "sketchIndex": idx }),
    );

    let _ = call_json(
        &host,
        METHOD_SKETCH3_D_DELETE,
        json!({ "sketchIndex": idx }),
    );
    let _ = call_json(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(
        call_json(&host, METHOD_SKETCH3_D_LIST, json!({}))["sketches"]
            .as_array()
            .map_or(0, Vec::len),
        1
    );
}

#[test]
fn wave3_sketch3d_rejects_invalid_inputs_cleanly() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = Sketch3dGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    let _ = call_json(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "Sketch3dErrPart" }),
    );
    let _ = call_json(&host, METHOD_SKETCH3_D_CREATE, json!({}));
    for (method, payload) in [
        (METHOD_SKETCH3_D_GET, json!({ "sketchIndex": 9 })),
        (
            METHOD_SKETCH3_D_SET_PROPERTY,
            json!({ "sketchIndex": 0, "property": "bogus", "value": "true" }),
        ),
        (
            METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
            json!({ "sketchIndex": 0, "kind": "unknown" }),
        ),
        (
            METHOD_SKETCH3_D_TRANSFORM,
            json!({ "sketchIndex": 0, "op": "warp", "entities": [] }),
        ),
    ] {
        let raw = serde_json::to_vec(&payload).expect("json");
        assert!(
            host.call(method, &raw).is_err(),
            "expected {method} to reject invalid payload"
        );
    }
}
