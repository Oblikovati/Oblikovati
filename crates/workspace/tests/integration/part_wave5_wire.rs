// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for Wave 5 Part wire handlers:
//! feature lifecycle (`delete`, `dependencies`, `rename`, `reorder`, `setSuppressed`),
//! work-feature lifecycle (`workFeatures.delete`, `workFeatures.setVisible`),
//! body display/geometry/tessellation queries, `model.tree`, `model.physicalProperties`,
//! `analysis.massProperties`, `analysis.modelHealth`, and `threads.*` (#4305).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct PartWireGuids(u64);

impl GuidSource for PartWireGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("55550000-0000-4000-8000-{:012x}", self.0)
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

fn setup_box_part(host: &dyn Caller) -> u64 {
    call(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "Wave5Part" }),
    );
    let sketch = call(host, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }));
    let sk = sketch["sketchIndex"].as_i64().expect("sketchIndex");
    call(
        host,
        METHOD_SKETCH_RECTANGLE,
        json!({ "sketchIndex": sk, "width": "20 mm", "height": "20 mm" }),
    );
    let feat = call(
        host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "extrude",
            "args": { "sketchIndex": sk, "distance": "20 mm" }
        }),
    );
    feat["id"].as_u64().expect("feature id")
}

#[test]
fn part_wave5_feature_and_work_feature_lifecycle_handlers() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = PartWireGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    let feat_id = setup_box_part(&host);

    let renamed = call(
        &host,
        METHOD_FEATURES_RENAME,
        json!({ "id": feat_id, "name": "BaseCube" }),
    );
    assert_eq!(renamed["feature"]["name"], "BaseCube");

    let deps = call(
        &host,
        METHOD_FEATURES_DEPENDENCIES,
        json!({ "id": feat_id }),
    );
    assert_eq!(deps["id"], feat_id);
    assert!(!deps["sketchIds"].as_array().expect("sketchIds").is_empty());

    let suppressed = call(
        &host,
        METHOD_FEATURES_SET_SUPPRESSED,
        json!({ "id": feat_id, "suppressed": true }),
    );
    assert_eq!(suppressed["feature"]["suppressed"], true);
    let unsuppressed = call(
        &host,
        METHOD_FEATURES_SET_SUPPRESSED,
        json!({ "id": feat_id, "suppressed": false }),
    );
    assert_eq!(unsuppressed["feature"]["suppressed"], false);

    let plane = call(
        &host,
        METHOD_WORK_PLANES_CREATE,
        json!({
            "kind": oblikovati_api::types::WORK_PLANE_OFFSET.0,
            "refs": ["origin/plane/xy"],
            "offset": "10 mm"
        }),
    );
    let plane_ref = plane["ref"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| format!("plane/{}", plane["id"].as_u64().expect("plane id")));
    let vis = call(
        &host,
        METHOD_WORK_FEATURES_SET_VISIBLE,
        json!({ "ref": plane_ref, "visible": false }),
    );
    assert_eq!(vis["ok"], true);
    let origin_vis = call(
        &host,
        METHOD_WORK_FEATURES_SET_VISIBLE,
        json!({ "ref": "origin/plane/xy", "visible": false }),
    );
    assert_eq!(origin_vis["ok"], true);

    let reordered = call(
        &host,
        METHOD_FEATURES_REORDER,
        json!({ "id": feat_id, "newIndex": 0 }),
    );
    assert_eq!(reordered["feature"]["index"], 0);

    let del_datum = call(
        &host,
        METHOD_WORK_FEATURES_DELETE,
        json!({ "ref": plane_ref }),
    );
    assert_eq!(del_datum["deleted"].as_array().expect("deleted").len(), 1);

    let del_feat = call(&host, METHOD_FEATURES_DELETE, json!({ "id": feat_id }));
    assert_eq!(del_feat["deleted"], true);
}

#[test]
fn part_wave5_body_queries_model_analysis_and_threads_handlers() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = PartWireGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    let _feat_id = setup_box_part(&host);

    let renamed = call(
        &host,
        METHOD_BODY_RENAME,
        json!({ "bodyIndex": 0, "name": "Housing" }),
    );
    assert_eq!(renamed["name"], "Housing");

    let hidden = call(
        &host,
        METHOD_BODY_SET_VISIBLE,
        json!({ "bodyIndex": 0, "visible": false }),
    );
    assert_eq!(hidden["visible"], false);

    let bbox = call(&host, METHOD_BODY_RANGE_BOX, json!({ "bodyIndex": 0 }));
    assert_eq!(bbox["min"].as_array().expect("min").len(), 3);
    assert_eq!(bbox["max"].as_array().expect("max").len(), 3);

    let inside = call(
        &host,
        METHOD_BODY_IS_POINT_INSIDE,
        json!({ "bodyIndex": 0, "point": [1.0, 1.0, 1.0] }),
    );
    assert_eq!(inside["containment"], "inside");

    let valid = call(
        &host,
        METHOD_BODY_VALIDATE,
        json!({ "bodyIndex": 0, "checkLevel": 1 }),
    );
    assert_eq!(valid["valid"], true);

    let shells = call(&host, METHOD_BODY_SHELLS, json!({ "bodyIndex": 0 }));
    assert_eq!(shells["shells"].as_array().expect("shells").len(), 1);

    let wires = call(&host, METHOD_BODY_WIRES, json!({ "bodyIndex": 0 }));
    assert!(wires["wires"].is_null() || wires["wires"].is_array());

    let convex = call(
        &host,
        METHOD_BODY_CONVEXITY_EDGES,
        json!({ "bodyIndex": 0, "collection": "allConvex" }),
    );
    assert!(!convex["edges"].as_array().expect("convex edges").is_empty());

    let facets = call(
        &host,
        METHOD_BODY_CALCULATE_FACETS,
        json!({ "bodyIndex": 0, "tolerance": 0.1 }),
    );
    assert!(facets["vertexCount"].as_i64().unwrap_or(0) > 0);

    let strokes = call(
        &host,
        METHOD_BODY_CALCULATE_STROKES,
        json!({ "bodyIndex": 0, "tolerance": 0.1 }),
    );
    assert!(strokes["vertexCount"].as_i64().unwrap_or(0) > 0);

    let bound = call(
        &host,
        METHOD_BODY_BIND_TRANSIENT_KEY,
        json!({ "bodyIndex": 0, "transientKey": 1 }),
    );
    assert_eq!(bound["found"], true);

    let tree = call(&host, METHOD_MODEL_TREE, json!({}));
    assert_eq!(tree["document"], "Wave5Part");
    assert_eq!(tree["bodies"], 1);

    let phys = call(&host, METHOD_MODEL_PHYSICAL_PROPERTIES, json!({}));
    assert!((phys["volume"].as_f64().expect("volume") - 8.0).abs() < 1e-3);

    let mass = call(&host, METHOD_ANALYSIS_MASS_PROPERTIES, json!({}));
    assert!((mass["volumeMm3"].as_f64().expect("volumeMm3") - 8000.0).abs() < 1e-1);

    let health = call(&host, METHOD_ANALYSIS_MODEL_HEALTH, json!({}));
    assert_eq!(health["overall"], "ok");
    assert_eq!(health["sickCount"], 0);

    let tbl = call(
        &host,
        METHOD_THREADS_TABLE_QUERY,
        json!({ "threadType": "ISO", "nominalSize": "M8" }),
    );
    assert!(
        !tbl["designations"]
            .as_array()
            .expect("designations")
            .is_empty()
    );

    let resolved = call(
        &host,
        METHOD_THREADS_RESOLVE,
        json!({ "designation": "M8x1.25", "class": "6g" }),
    );
    assert_eq!(resolved["majorDiameter"], 8.0);
    assert_eq!(resolved["pitch"], 1.25);
}
