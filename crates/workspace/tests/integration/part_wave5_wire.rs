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
    let sk = sketch_square(host);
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

fn sketch_square(host: &dyn Caller) -> i64 {
    let sketch = call(host, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }));
    let sk = sketch["sketchIndex"].as_i64().expect("sketchIndex");
    call(
        host,
        METHOD_SKETCH_RECTANGLE,
        json!({ "sketchIndex": sk, "width": "20 mm", "height": "20 mm" }),
    );
    sk
}

/// Run `check` against a fresh in-memory host holding one 20 mm extruded cube.
fn with_box_part(check: impl FnOnce(&dyn Caller, u64)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = PartWireGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    let feat_id = setup_box_part(&host);
    check(&host, feat_id);
}

fn create_offset_plane_ref(host: &dyn Caller) -> String {
    let plane = call(
        host,
        METHOD_WORK_PLANES_CREATE,
        json!({
            "kind": oblikovati_api::types::WORK_PLANE_OFFSET.0,
            "refs": ["origin/plane/xy"],
            "offset": "10 mm"
        }),
    );
    plane["ref"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| format!("plane/{}", plane["id"].as_u64().expect("plane id")))
}

fn set_suppressed(host: &dyn Caller, feat_id: u64, suppressed: bool) {
    let reply = call(
        host,
        METHOD_FEATURES_SET_SUPPRESSED,
        json!({ "id": feat_id, "suppressed": suppressed }),
    );
    assert_eq!(reply["feature"]["suppressed"], suppressed);
}

fn set_work_feature_visible(host: &dyn Caller, work_ref: &str, visible: bool) {
    let reply = call(
        host,
        METHOD_WORK_FEATURES_SET_VISIBLE,
        json!({ "ref": work_ref, "visible": visible }),
    );
    assert_eq!(reply["ok"], true, "setVisible({work_ref:?}, {visible})");
}

#[test]
fn part_wave5_feature_rename_dependencies_and_suppression() {
    with_box_part(|host, feat_id| {
        let renamed = call(
            host,
            METHOD_FEATURES_RENAME,
            json!({ "id": feat_id, "name": "BaseCube" }),
        );
        assert_eq!(renamed["feature"]["name"], "BaseCube");
        let deps = call(host, METHOD_FEATURES_DEPENDENCIES, json!({ "id": feat_id }));
        assert_eq!(deps["id"], feat_id);
        assert!(!deps["sketchIds"].as_array().expect("sketchIds").is_empty());
        set_suppressed(host, feat_id, true);
        set_suppressed(host, feat_id, false);
    });
}

#[test]
fn part_wave5_work_feature_visibility_and_delete() {
    with_box_part(|host, _| {
        let plane_ref = create_offset_plane_ref(host);
        set_work_feature_visible(host, &plane_ref, false);
        set_work_feature_visible(host, "origin/plane/xy", false);
        let del_datum = call(
            host,
            METHOD_WORK_FEATURES_DELETE,
            json!({ "ref": plane_ref }),
        );
        assert_eq!(del_datum["deleted"].as_array().expect("deleted").len(), 1);
    });
}

#[test]
fn part_wave5_feature_reorder_and_delete() {
    with_box_part(|host, feat_id| {
        let reordered = call(
            host,
            METHOD_FEATURES_REORDER,
            json!({ "id": feat_id, "newIndex": 0 }),
        );
        assert_eq!(reordered["feature"]["index"], 0);
        let del_feat = call(host, METHOD_FEATURES_DELETE, json!({ "id": feat_id }));
        assert_eq!(del_feat["deleted"], true);
    });
}

#[test]
fn part_wave5_body_rename_and_visibility() {
    with_box_part(|host, _| {
        let renamed = call(
            host,
            METHOD_BODY_RENAME,
            json!({ "bodyIndex": 0, "name": "Housing" }),
        );
        assert_eq!(renamed["name"], "Housing");
        let hidden = call(
            host,
            METHOD_BODY_SET_VISIBLE,
            json!({ "bodyIndex": 0, "visible": false }),
        );
        assert_eq!(hidden["visible"], false);
    });
}

#[test]
fn part_wave5_body_transient_key() {
    with_box_part(|host, _| {
        let bound = call(
            host,
            METHOD_BODY_BIND_TRANSIENT_KEY,
            json!({ "bodyIndex": 0, "transientKey": 1 }),
        );
        assert_eq!(bound["found"], true);
    });
}

#[test]
fn part_wave5_body_range_box_and_containment() {
    with_box_part(|host, _| {
        let bbox = call(host, METHOD_BODY_RANGE_BOX, json!({ "bodyIndex": 0 }));
        assert_eq!(bbox["min"].as_array().expect("min").len(), 3);
        assert_eq!(bbox["max"].as_array().expect("max").len(), 3);
        let inside = call(
            host,
            METHOD_BODY_IS_POINT_INSIDE,
            json!({ "bodyIndex": 0, "point": [1.0, 1.0, 1.0] }),
        );
        assert_eq!(inside["containment"], "inside");
    });
}

#[test]
fn part_wave5_body_validity_and_topology_queries() {
    with_box_part(|host, _| {
        let valid = call(
            host,
            METHOD_BODY_VALIDATE,
            json!({ "bodyIndex": 0, "checkLevel": 1 }),
        );
        assert_eq!(valid["valid"], true);
        let shells = call(host, METHOD_BODY_SHELLS, json!({ "bodyIndex": 0 }));
        assert_eq!(shells["shells"].as_array().expect("shells").len(), 1);
        let wires = call(host, METHOD_BODY_WIRES, json!({ "bodyIndex": 0 }));
        assert!(wires["wires"].is_null() || wires["wires"].is_array());
        let convex = call(
            host,
            METHOD_BODY_CONVEXITY_EDGES,
            json!({ "bodyIndex": 0, "collection": "allConvex" }),
        );
        assert!(!convex["edges"].as_array().expect("convex edges").is_empty());
    });
}

#[test]
fn part_wave5_body_facet_and_stroke_display_queries() {
    with_box_part(|host, _| {
        for method in [METHOD_BODY_CALCULATE_FACETS, METHOD_BODY_CALCULATE_STROKES] {
            let reply = call(host, method, json!({ "bodyIndex": 0, "tolerance": 0.1 }));
            assert!(
                reply["vertexCount"].as_i64().unwrap_or(0) > 0,
                "{method}: expected vertexCount > 0, got {reply}"
            );
        }
    });
}

#[test]
fn part_wave5_model_tree_mass_and_health_queries() {
    with_box_part(|host, _| {
        let tree = call(host, METHOD_MODEL_TREE, json!({}));
        assert_eq!(tree["document"], "Wave5Part");
        assert_eq!(tree["bodies"], 1);
        let phys = call(host, METHOD_MODEL_PHYSICAL_PROPERTIES, json!({}));
        // tol:metric 20 mm cube = 8 cm^3 from the analytic B-rep; 1e-3 cm^3 covers binary64 rounding.
        assert!((phys["volume"].as_f64().expect("volume") - 8.0).abs() < 1e-3);
        let mass = call(host, METHOD_ANALYSIS_MASS_PROPERTIES, json!({}));
        // tol:metric same cube in mm^3 (8000); 0.1 mm^3 is the same relative bound as above.
        assert!((mass["volumeMm3"].as_f64().expect("volumeMm3") - 8000.0).abs() < 1e-1);
        let health = call(host, METHOD_ANALYSIS_MODEL_HEALTH, json!({}));
        assert_eq!(health["overall"], "ok");
        assert_eq!(health["sickCount"], 0);
    });
}

#[test]
fn part_wave5_thread_table_and_resolve_handlers() {
    with_box_part(|host, _| {
        let tbl = call(
            host,
            METHOD_THREADS_TABLE_QUERY,
            json!({ "threadType": "ISO", "nominalSize": "M8" }),
        );
        let designations = tbl["designations"].as_array().expect("designations");
        assert!(!designations.is_empty());
        let resolved = call(
            host,
            METHOD_THREADS_RESOLVE,
            json!({ "designation": "M8x1.25", "class": "6g" }),
        );
        assert_eq!(resolved["majorDiameter"], 8.0);
        assert_eq!(resolved["pitch"], 1.25);
    });
}

#[test]
fn features_perf_reports_the_telemetry_of_the_last_evaluation() {
    with_box_part(|host, feature| {
        let one = call(host, "features.perf", json!({ "id": feature }));
        assert_eq!(one["perf"]["outputFaceCount"], 6, "{one}");
        assert!(one["perf"]["wallMs"].as_f64().unwrap() >= 0.0, "{one}");
        let all = call(host, "features.perf", json!({}));
        assert_eq!(all["features"][0]["perf"]["outputFaceCount"], 6, "{all}");
        let unknown = host.call("features.perf", br#"{"name":"Nope"}"#);
        let error = unknown.unwrap_err();
        assert!(error.0.contains("Nope"), "{error}");
    });
}

#[test]
fn brep_operations_on_a_document_body_leave_only_their_result_handle() {
    with_box_part(|host, _| {
        let section = json!({
            "source": {"bodyIndex": 0},
            "planeOrigin": [0, 0, 1],
            "planeNormal": [0, 0, 1],
        });
        let result = call(host, METHOD_BREP_SECTION_WITH_PLANE, section);
        let live = call(host, METHOD_BREP_LIST, json!({}));
        assert_eq!(live["handles"], json!([result["handle"]]), "{live}");
        let offset = json!({"handle": result["handle"], "wireIndex": 0, "distance": 1.0, "normal": [0, 0, 1]});
        let refused = host.call(METHOD_WIRE_OFFSET_PLANAR, offset.to_string().as_bytes());
        assert!(refused.unwrap_err().0.contains("not supported yet"));
    });
}
