// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for all 27 bounded-context `METHOD_SKETCH3_D_*` wire handlers in `oblikovati-sketch`.
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::*;
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{DocumentSketches, Sketch2D, Sketch3D, SketchEntityId, SketchPlane};
use serde_json::json;

fn call_cmd(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
    method: &str,
    body: serde_json::Value,
) -> serde_json::Value {
    let raw = serde_json::to_vec(&body).expect("encode");
    let reply = Sketch3D::dispatch_wire_command(sketches, params, ids, method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

fn call_query(
    sketches: &DocumentSketches,
    method: &str,
    body: serde_json::Value,
) -> serde_json::Value {
    let raw = serde_json::to_vec(&body).expect("encode");
    let reply = Sketch3D::dispatch_wire_query(sketches, "doc-guid-1", method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

#[test]
fn wire_method_inventory_covers_all_27_endpoints() {
    assert_eq!(Sketch3D::WIRE_QUERY_METHODS.len(), 10);
    assert_eq!(Sketch3D::WIRE_COMMAND_METHODS.len(), 17);
    assert_eq!(Sketch3D::WIRE_METHODS.len(), 27);
}

#[test]
fn sketch3d_lifecycle_entities_constraints_dimensions_and_queries() {
    let mut sketches = DocumentSketches::default();
    let params = ParameterSheet::new(UnitsOfMeasure::default());
    let mut ids = RecipeIdAllocator::default();

    let created = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_CREATE,
        json!({"name": "S3D"}),
    );
    assert_eq!(created["sketchIndex"], 0);

    let listed = call_query(&sketches, METHOD_SKETCH3_D_LIST, json!({}));
    assert_eq!(listed["sketches"].as_array().expect("sketches").len(), 1);

    let info = call_query(&sketches, METHOD_SKETCH3_D_GET, json!({"sketchIndex": 0}));
    assert_eq!(info["name"], "S3D");

    let edit = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_EDIT,
        json!({"sketchIndex": 0}),
    );
    assert_eq!(edit["editing"], true);
    let while_editing = call_query(&sketches, METHOD_SKETCH3_D_GET, json!({"sketchIndex": 0}));
    assert_eq!(while_editing["editing"], true);
    let exit = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_EXIT_EDIT,
        json!({"sketchIndex": 0}),
    );
    assert_eq!(exit["editing"], false);
    let after_exit = call_query(&sketches, METHOD_SKETCH3_D_GET, json!({"sketchIndex": 0}));
    assert_eq!(after_exit["editing"], false);

    let renamed = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_SET_PROPERTY,
        json!({"sketchIndex": 0, "property": "name", "value": "Renamed3D"}),
    );
    assert_eq!(renamed["name"], "Renamed3D");
    let dims_off = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_SET_PROPERTY,
        json!({"sketchIndex": 0, "property": "dimensionsVisible", "value": "false"}),
    );
    assert_eq!(dims_off["dimensionsVisible"], false);
    let defer_on = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_SET_PROPERTY,
        json!({"sketchIndex": 0, "property": "deferUpdates", "value": "true"}),
    );
    assert_eq!(defer_on["deferUpdates"], true);
    let colored = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_SET_PROPERTY,
        json!({"sketchIndex": 0, "property": "color", "value": "#336699"}),
    );
    assert_eq!(colored["color"], "#336699");

    // Add 3 lines forming a closed triangle for paths/profiles/regionProperties.
    let l1 = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0]]
        }),
    );
    let l2 = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "line", "points": [[4.0, 0.0, 0.0], [0.0, 3.0, 0.0]]
        }),
    );
    let l1_id = l1["entityId"].as_u64().expect("l1");
    let l2_id = l2["entityId"].as_u64().expect("l2");

    // Add bend, arc, spline, helix, equationCurve.
    let _arc = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "arc",
            "points": [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
        }),
    );
    let spline = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "spline",
            "points": [[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [2.0, 0.0, 2.0]]
        }),
    );
    let spline_id = spline["entityId"].as_u64().expect("spline");
    let helix = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "helical",
            "points": [[0.0, 0.0, 0.0]], "radius": "10 mm", "pitch": "5 mm", "revolutions": 2.0
        }),
    );
    let helix_id = helix["entityId"].as_u64().expect("helix");
    let _eq = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "equationCurve",
            "xExpr": "t", "yExpr": "t", "zExpr": "0", "t0": 0.0, "t1": 1.0
        }),
    );
    let _bend = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "bend", "lines": [l1_id, l2_id], "radius": "2 mm"
        }),
    );

    // Edit helix & spline handle.
    let edited_helix = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_EDIT_HELIX,
        json!({
            "sketchIndex": 0, "entity": helix_id, "pitch": "8 mm", "revolutions": 3.0
        }),
    );
    assert!((edited_helix["revolutions"].as_f64().expect("revs") - 3.0).abs() < 1e-6);

    let handle = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_SET_SPLINE_HANDLE,
        json!({
            "sketchIndex": 0, "spline": spline_id, "fitPointIndex": 0, "active": true, "tangent": [1.0, 0.0, 0.0], "weight": 2.0
        }),
    );
    let handle_id = handle["handleId"].as_u64().expect("handle");
    assert!(handle_id > 0);
    assert_eq!(sketches.spatial_sketches()[0].spline_handles().len(), 1);
    assert_eq!(
        sketches.spatial_sketches()[0].spline_handles()[0].id.0,
        handle_id
    );

    // Constraints + deleteConstraint.
    let c_res = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        json!({
            "sketchIndex": 0, "kind": "parallelToXAxis", "entities": [l1_id]
        }),
    );
    assert_eq!(c_res["index"], 0);
    let c_list = call_query(
        &sketches,
        METHOD_SKETCH3_D_CONSTRAINTS,
        json!({"sketchIndex": 0}),
    );
    assert_eq!(
        c_list["constraints"].as_array().expect("constraints").len(),
        1
    );
    let _ = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_DELETE_CONSTRAINT,
        json!({
            "sketchIndex": 0, "constraintIndex": 0
        }),
    );

    // Dimensions + driveDimension.
    let d_res = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_DIMENSION,
        json!({
            "sketchIndex": 0, "kind": "lineLength", "entities": [l1_id], "expression": "50 mm"
        }),
    );
    assert_eq!(d_res["index"], 0);
    let d_list = call_query(
        &sketches,
        METHOD_SKETCH3_D_DIMENSIONS,
        json!({"sketchIndex": 0}),
    );
    assert_eq!(d_list["dimensions"].as_array().expect("dims").len(), 1);
    let _ = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_DRIVE_DIMENSION,
        json!({
            "sketchIndex": 0, "dimensionIndex": 0, "expression": "60 mm"
        }),
    );

    // Surface curves: offset, onFace, projectToSurface, intersection, silhouette.
    let _ = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({
            "sketchIndex": 0, "kind": "offset", "sourceEntityId": l1_id, "normal": [0.0, 0.0, 1.0], "offsetDistance": 1.0
        }),
    );
    let _ = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({
            "sketchIndex": 0, "kind": "onFace", "faceRefs": ["xy"], "uv": [0.0, 0.0, 1.0, 0.0, 1.0, 1.0]
        }),
    );
    let _ = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({
            "sketchIndex": 0, "kind": "projectToSurface", "faceRefs": ["xy"], "sourceEntityId": l1_id
        }),
    );
    let _ = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({
            "sketchIndex": 0, "kind": "intersection", "faceRefs": ["xy", "xz"]
        }),
    );
    // Include origin ref & 2D sketch entity.
    let inc = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_INCLUDE,
        json!({
            "sketchIndex": 0, "refs": ["origin/point/center", "origin/axis/x"]
        }),
    );
    assert_eq!(inc["healthy"], true);

    let mut geom2d = Sketch2D::default();
    let p2d = SketchEntityId(ids.allocate().expect("id"));
    geom2d.add_point(p2d, [1.0, 2.0]).expect("add point");
    let sk2d_id = oblikovati_sketch::DocumentSketchId(ids.allocate().expect("id"));
    sketches
        .add(sk2d_id, "Sketch1", SketchPlane::xy(), geom2d)
        .expect("add 2d");
    let inc2 = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_INCLUDE_SKETCH,
        json!({
            "sketchIndex": 0, "sourceSketchIndex": 0, "entityIDs": [p2d.0]
        }),
    );
    assert_eq!(inc2["healthy"], true);

    // Transform, solve, status, entities, paths, referenceKey, delete.
    let _ = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_TRANSFORM,
        json!({
            "sketchIndex": 0, "op": "move", "entities": [l1_id], "vector": [1.0, 0.0, 0.0]
        }),
    );
    let solved = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_SOLVE,
        json!({"sketchIndex": 0}),
    );
    assert_eq!(solved["converged"], true);
    let status = call_query(
        &sketches,
        METHOD_SKETCH3_D_CONSTRAINT_STATUS,
        json!({"sketchIndex": 0}),
    );
    assert!(status["variables"].as_i64().expect("vars") > 0);
    let ents = call_query(
        &sketches,
        METHOD_SKETCH3_D_ENTITIES,
        json!({"sketchIndex": 0}),
    );
    assert!(!ents["entities"].as_array().expect("ents").is_empty());
    let paths = call_query(&sketches, METHOD_SKETCH3_D_PATHS, json!({"sketchIndex": 0}));
    assert!(paths["paths"].is_array());
    let rkey = call_query(
        &sketches,
        METHOD_SKETCH3_D_REFERENCE_KEY,
        json!({"sketchIndex": 0}),
    );
    assert!(
        rkey["referenceKey"]
            .as_str()
            .expect("rkey")
            .contains(":sketch3d:")
    );

    let del = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_DELETE,
        json!({"sketchIndex": 0}),
    );
    assert_eq!(del["ok"], true);
}

#[test]
fn sketch3d_profiles_and_region_properties_integrate_closed_loop() {
    let mut sketches = DocumentSketches::default();
    let params = ParameterSheet::new(UnitsOfMeasure::default());
    let mut ids = RecipeIdAllocator::default();

    let _ = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_CREATE,
        json!({}),
    );
    let p0 = SketchEntityId(ids.allocate().expect("id"));
    let p1 = SketchEntityId(ids.allocate().expect("id"));
    let p2 = SketchEntityId(ids.allocate().expect("id"));
    let l0 = SketchEntityId(ids.allocate().expect("id"));
    let l1 = SketchEntityId(ids.allocate().expect("id"));
    let l2 = SketchEntityId(ids.allocate().expect("id"));
    let sketch = Sketch3D::from_point_line_coords(
        sketches.spatial_sketches()[0].id(),
        Some("Loop".into()),
        vec![
            (p0, [0.0, 0.0, 0.0]),
            (p1, [4.0, 0.0, 0.0]),
            (p2, [0.0, 3.0, 0.0]),
        ],
        vec![(l0, [p0, p1]), (l1, [p1, p2]), (l2, [p2, p0])],
    )
    .expect("triangle");
    sketches.replace_spatial(sketch).expect("replace");

    let profs = call_query(
        &sketches,
        METHOD_SKETCH3_D_PROFILES,
        json!({"sketchIndex": 0}),
    );
    let arr = profs["profiles"].as_array().expect("profiles");
    assert_eq!(arr.len(), 1);
    assert!((arr[0]["area"].as_f64().expect("area") - 6.0).abs() < 1e-6);

    let rp = call_query(
        &sketches,
        METHOD_SKETCH3_D_REGION_PROPERTIES,
        json!({
            "sketchIndex": 0, "profileIndex": 0, "accuracy": "high"
        }),
    );
    assert!((rp["area"].as_f64().expect("area") - 6.0).abs() < 1e-6);
}
