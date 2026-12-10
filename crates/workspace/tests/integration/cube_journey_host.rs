// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for the `#3857` parameter-driven 10 mm -> 20 mm
//! cube journey: `size` parameter, constrained rectangle (`DOF = 0`), `sketch.addDimension`,
//! `sketch.rectangle`, Extrude driven by `size`, per-face geometry/area/reference-key checks,
//! parameter edit `10 mm -> 20 mm`, undo/redo, `.opd` save/reopen, and named declines.

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct CubeTestGuids(u64);

impl GuidSource for CubeTestGuids {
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

fn assert_cube_metrics(host: &dyn Caller, edge_mm: f64) {
    let props = call(host, METHOD_BODY_PHYSICAL_PROPS, json!({ "bodyIndex": 0 }));
    let vol = props["volumeMm3"].as_f64().expect("volumeMm3");
    let area = props["surfaceAreaMm2"].as_f64().expect("surfaceAreaMm2");
    let expected_vol = edge_mm.powi(3);
    let expected_area = 6.0 * edge_mm.powi(2);
    assert!(
        (vol - expected_vol).abs() < 1e-2,
        "volume {vol} mm3 vs expected {expected_vol} mm3"
    );
    assert!(
        (area - expected_area).abs() < 1e-2,
        "surface area {area} mm2 vs expected {expected_area} mm2"
    );
    let bodies = call(host, METHOD_BODY_LIST, json!({}));
    let info = &bodies["bodies"].as_array().unwrap()[0];
    assert_eq!(info["faces"], 6);
    assert_eq!(info["edges"], 12);
    assert_eq!(info["vertices"], 8);
    let keys = call(host, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let body = &keys["bodies"].as_array().unwrap()[0];
    assert_eq!(body["faces"].as_array().unwrap().len(), 6);
    assert_eq!(body["edges"].as_array().unwrap().len(), 12);
}

fn face_keys(host: &dyn Caller) -> Vec<String> {
    let keys = call(host, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    keys["bodies"].as_array().unwrap()[0]["faces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["key"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn parameter_driven_cube_journey_10mm_to_20mm_undo_redo_and_reopen() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = CubeTestGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");

    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "CubeJourney" }),
    );
    call(
        &host,
        METHOD_PARAMETERS_ADD,
        json!({ "name": "size", "expression": "10 mm" }),
    );
    let sk = call(&host, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }))["sketchIndex"]
        .as_i64()
        .unwrap();

    // Draw 4 lines forming a closed rectangle and apply coincident, horizontal, vertical,
    // ground, and dimensional constraints driven by `size` until DOF == 0.
    let l_bot = call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({ "sketchIndex": sk, "kind": "line", "points": [[0.0, 0.0], [10.0, 0.0]] }),
    );
    let l_right = call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({ "sketchIndex": sk, "kind": "line", "points": [[10.0, 0.0], [10.0, 10.0]] }),
    );
    let l_top = call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({ "sketchIndex": sk, "kind": "line", "points": [[10.0, 10.0], [0.0, 10.0]] }),
    );
    let l_left = call(
        &host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({ "sketchIndex": sk, "kind": "line", "points": [[0.0, 10.0], [0.0, 0.0]] }),
    );
    let p0 = l_bot["pointIds"][0].as_u64().unwrap();
    let p1 = l_bot["pointIds"][1].as_u64().unwrap();
    let p3 = l_left["pointIds"][0].as_u64().unwrap();

    call(
        &host,
        METHOD_SKETCH_ADD_CONSTRAINT,
        json!({ "sketchIndex": sk, "kind": "ground", "entities": [p0] }),
    );
    for lid in [
        l_bot["entityId"].as_u64().unwrap(),
        l_top["entityId"].as_u64().unwrap(),
    ] {
        call(
            &host,
            METHOD_SKETCH_ADD_CONSTRAINT,
            json!({ "sketchIndex": sk, "kind": "horizontal", "entities": [lid] }),
        );
    }
    for lid in [
        l_right["entityId"].as_u64().unwrap(),
        l_left["entityId"].as_u64().unwrap(),
    ] {
        call(
            &host,
            METHOD_SKETCH_ADD_CONSTRAINT,
            json!({ "sketchIndex": sk, "kind": "vertical", "entities": [lid] }),
        );
    }
    let dim_w = call(
        &host,
        METHOD_SKETCH_ADD_DIMENSION,
        json!({
            "sketchIndex": sk,
            "kind": "distance",
            "orientation": "horizontal",
            "entities": [p0, p1],
            "expression": "size",
        }),
    );
    assert_eq!(dim_w["kind"], "distance");
    let dim_h = call(
        &host,
        METHOD_SKETCH_ADD_DIMENSION,
        json!({
            "sketchIndex": sk,
            "kind": "distance",
            "orientation": "vertical",
            "entities": [p0, p3],
            "expression": "size",
        }),
    );
    assert_eq!(dim_h["dof"], 0, "constrained rectangle must reach DOF = 0");

    let status = call(
        &host,
        METHOD_SKETCH_CONSTRAINT_STATUS,
        json!({ "sketchIndex": sk }),
    );
    assert_eq!(status["dof"], 0);
    let dims = call(
        &host,
        METHOD_SKETCH_DIMENSIONS,
        json!({ "sketchIndex": sk }),
    );
    assert_eq!(dims["dimensions"].as_array().unwrap().len(), 2);

    // Extrude driven by `size` -> 10 x 10 x 10 mm cube.
    call(
        &host,
        METHOD_FEATURES_ADD,
        json!({ "kind": "extrude", "args": { "sketchIndex": sk, "distance": "size" } }),
    );
    assert_cube_metrics(&host, 10.0);
    let initial_keys = face_keys(&host);
    assert_eq!(initial_keys.len(), 6);
    for fk in &initial_keys {
        let fg = call(
            &host,
            METHOD_BODY_FACE_GEOMETRY,
            json!({ "bodyIndex": 0, "faceKey": fk }),
        );
        assert_eq!(fg["surface"]["kind"], "plane");
    }

    // Edit size -> 20 mm -> 20 x 20 x 20 mm cube (8000 mm3, 2400 mm2).
    call(
        &host,
        METHOD_PARAMETERS_SET,
        json!({ "name": "size", "expression": "20 mm" }),
    );
    assert_cube_metrics(&host, 20.0);
    let grown_keys = face_keys(&host);
    assert_eq!(
        grown_keys, initial_keys,
        "persistent face keys survive recompute"
    );

    // Undo -> 10 mm, Redo -> 20 mm.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert_cube_metrics(&host, 10.0);
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert_cube_metrics(&host, 20.0);

    // Save and reopen .opd; persistent face reference keys remain intact.
    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": "cube-journey.opd" }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": "cube-journey.opd" }),
    );
    assert_cube_metrics(&host, 20.0);
    let reopened_keys = face_keys(&host);
    assert_eq!(
        reopened_keys, initial_keys,
        "persistent face keys survive .opd save and reopen"
    );

    // Named declines for invalid inputs.
    assert!(
        !call_err(
            &host,
            METHOD_SKETCH_ADD_DIMENSION,
            json!({ "sketchIndex": sk, "kind": "distance", "entities": [p0, p1], "expression": "" }),
        )
        .is_empty()
    );
    assert!(
        !call_err(
            &host,
            METHOD_FEATURES_ADD,
            json!({ "kind": "extrude", "args": { "sketchIndex": sk, "distance": "0 mm" } }),
        )
        .is_empty()
    );
    assert!(
        !call_err(
            &host,
            METHOD_FEATURES_ADD,
            json!({ "kind": "extrude", "args": { "sketchIndex": sk, "distance": "missing_param" } }),
        )
        .is_empty()
    );
}

#[test]
fn sketch_rectangle_wire_helper_produces_zero_dof_parametric_cube() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = CubeTestGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");

    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "RectShortcutCube" }),
    );
    call(
        &host,
        METHOD_PARAMETERS_ADD,
        json!({ "name": "size", "expression": "10 mm" }),
    );
    let sk = call(&host, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }))["sketchIndex"]
        .as_i64()
        .unwrap();
    let rect = call(
        &host,
        METHOD_SKETCH_RECTANGLE,
        json!({ "sketchIndex": sk, "width": "size", "height": "size" }),
    );
    assert_eq!(rect["profiles"], 1);
    let status = call(
        &host,
        METHOD_SKETCH_CONSTRAINT_STATUS,
        json!({ "sketchIndex": sk }),
    );
    assert_eq!(status["dof"], 0);
    call(
        &host,
        METHOD_FEATURES_ADD,
        json!({ "kind": "extrude", "args": { "sketchIndex": sk, "distance": "size" } }),
    );
    assert_cube_metrics(&host, 10.0);
    call(
        &host,
        METHOD_PARAMETERS_SET,
        json!({ "name": "size", "expression": "20 mm" }),
    );
    assert_cube_metrics(&host, 20.0);
}
