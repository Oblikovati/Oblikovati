// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for all 27 bounded-context `METHOD_SKETCH3_D_*` wire handlers in `oblikovati-sketch`.
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::*;
use oblikovati_sketch::{Sketch2D, Sketch3D, SketchEntityId, SketchPlane};
use serde_json::json;

mod common;
use common::WireFixture;

#[test]
fn wire_method_inventory_covers_all_27_endpoints() {
    assert_eq!(Sketch3D::WIRE_QUERY_METHODS.len(), 10);
    assert_eq!(Sketch3D::WIRE_COMMAND_METHODS.len(), 17);
    assert_eq!(Sketch3D::WIRE_METHODS.len(), 27);
}

/// Entity ids the long sketch3d wire round trip reuses across its phases.
struct DrawnIds {
    l1: u64,
    spline: u64,
    helix: u64,
}

#[test]
fn sketch3d_lifecycle_entities_constraints_dimensions_and_queries() {
    let mut fx = WireFixture::new();
    create_and_list(&mut fx);
    assert_edit_mode_round_trip(&mut fx);
    assert_name_and_visibility_properties(&mut fx);
    assert_defer_and_color_properties(&mut fx);
    let ids = draw_lines_and_curves(&mut fx);
    edit_helix_and_spline_handle(&mut fx, &ids);
    constraint_round_trip(&mut fx, &ids);
    dimension_round_trip(&mut fx, &ids);
    add_offset_and_on_face_curves(&mut fx, &ids);
    add_projected_and_intersection_curves(&mut fx, &ids);
    include_origin_and_2d_refs(&mut fx);
    transform_and_solve(&mut fx, &ids);
    query_entities_paths_and_key(&mut fx);
    let del = fx.cmd(METHOD_SKETCH3_D_DELETE, json!({"sketchIndex": 0}));
    assert_eq!(del["ok"], true);
}

fn create_and_list(fx: &mut WireFixture) {
    let created = fx.cmd(METHOD_SKETCH3_D_CREATE, json!({"name": "S3D"}));
    assert_eq!(created["sketchIndex"], 0);

    let listed = fx.query(METHOD_SKETCH3_D_LIST, json!({}));
    assert_eq!(listed["sketches"].as_array().expect("sketches").len(), 1);

    let info = fx.query(METHOD_SKETCH3_D_GET, json!({"sketchIndex": 0}));
    assert_eq!(info["name"], "S3D");
}

fn assert_edit_mode_round_trip(fx: &mut WireFixture) {
    let edit = fx.cmd(METHOD_SKETCH3_D_EDIT, json!({"sketchIndex": 0}));
    assert_eq!(edit["editing"], true);
    let while_editing = fx.query(METHOD_SKETCH3_D_GET, json!({"sketchIndex": 0}));
    assert_eq!(while_editing["editing"], true);
    let exit = fx.cmd(METHOD_SKETCH3_D_EXIT_EDIT, json!({"sketchIndex": 0}));
    assert_eq!(exit["editing"], false);
    let after_exit = fx.query(METHOD_SKETCH3_D_GET, json!({"sketchIndex": 0}));
    assert_eq!(after_exit["editing"], false);
}

fn assert_name_and_visibility_properties(fx: &mut WireFixture) {
    let renamed = fx.cmd(
        METHOD_SKETCH3_D_SET_PROPERTY,
        json!({"sketchIndex": 0, "property": "name", "value": "Renamed3D"}),
    );
    assert_eq!(renamed["name"], "Renamed3D");
    let dims_off = fx.cmd(
        METHOD_SKETCH3_D_SET_PROPERTY,
        json!({"sketchIndex": 0, "property": "dimensionsVisible", "value": "false"}),
    );
    assert_eq!(dims_off["dimensionsVisible"], false);
}

fn assert_defer_and_color_properties(fx: &mut WireFixture) {
    let defer_on = fx.cmd(
        METHOD_SKETCH3_D_SET_PROPERTY,
        json!({"sketchIndex": 0, "property": "deferUpdates", "value": "true"}),
    );
    assert_eq!(defer_on["deferUpdates"], true);
    let colored = fx.cmd(
        METHOD_SKETCH3_D_SET_PROPERTY,
        json!({"sketchIndex": 0, "property": "color", "value": "#336699"}),
    );
    assert_eq!(colored["color"], "#336699");
}

fn draw_lines_and_curves(fx: &mut WireFixture) -> DrawnIds {
    let (l1, l2) = draw_two_lines(fx);
    draw_arc(fx);
    let (spline, helix) = draw_spline_and_helix(fx);
    draw_equation_curve_and_bend(fx, l1, l2);
    DrawnIds { l1, spline, helix }
}

fn draw_two_lines(fx: &mut WireFixture) -> (u64, u64) {
    // Add 3 lines forming a closed triangle for paths/profiles/regionProperties.
    let l1 = fx.cmd(
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0]]
        }),
    );
    let l2 = fx.cmd(
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "line", "points": [[4.0, 0.0, 0.0], [0.0, 3.0, 0.0]]
        }),
    );
    let l1_id = l1["entityId"].as_u64().expect("l1");
    let l2_id = l2["entityId"].as_u64().expect("l2");

    (l1_id, l2_id)
}

fn draw_arc(fx: &mut WireFixture) {
    // Add bend, arc, spline, helix, equationCurve.
    let _arc = fx.cmd(
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "arc",
            "points": [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
        }),
    );
}

fn draw_spline_and_helix(fx: &mut WireFixture) -> (u64, u64) {
    let spline = fx.cmd(
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "spline",
            "points": [[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [2.0, 0.0, 2.0]]
        }),
    );
    let spline_id = spline["entityId"].as_u64().expect("spline");
    let helix = fx.cmd(
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "helical",
            "points": [[0.0, 0.0, 0.0]], "radius": "10 mm", "pitch": "5 mm", "revolutions": 2.0
        }),
    );
    let helix_id = helix["entityId"].as_u64().expect("helix");
    (spline_id, helix_id)
}

fn draw_equation_curve_and_bend(fx: &mut WireFixture, l1_id: u64, l2_id: u64) {
    let eq = fx.cmd(
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "equationCurve",
            "xExpr": "20*t", "yExpr": "0", "zExpr": "20*t", "t0": 0.0, "t1": 1.0
        }),
    );
    let eq_id = eq["entityId"].as_u64().expect("equationCurve id");
    let sketch = &fx.sketches.spatial_sketches()[0];
    let curve = sketch
        .equation_curves()
        .iter()
        .find(|c| c.id.0 == eq_id)
        .expect("committed equation curve");
    let end_pt = sketch
        .points()
        .iter()
        .find(|p| p.id == curve.end_point)
        .expect("equation curve end point");
    assert!(
        (end_pt.position[0] - 2.0).abs() < 1e-6 && (end_pt.position[2] - 2.0).abs() < 1e-6,
        "equation curve end point must match sampled cm units (20 mm = 2.0 cm), got {:?}",
        end_pt.position
    );
    let _bend = fx.cmd(
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": 0, "kind": "bend", "lines": [l1_id, l2_id], "radius": "2 mm"
        }),
    );
}

fn edit_helix_and_spline_handle(fx: &mut WireFixture, ids: &DrawnIds) {
    // Edit helix & spline handle.
    let edited_helix = fx.cmd(
        METHOD_SKETCH3_D_EDIT_HELIX,
        json!({
            "sketchIndex": 0, "entity": ids.helix, "pitch": "8 mm", "revolutions": 3.0
        }),
    );
    assert!((edited_helix["revolutions"].as_f64().expect("revs") - 3.0).abs() < 1e-6);
    set_spline_handle(fx, ids);
}

fn set_spline_handle(fx: &mut WireFixture, ids: &DrawnIds) {
    let handle = fx.cmd(METHOD_SKETCH3_D_SET_SPLINE_HANDLE,
        json!({
            "sketchIndex": 0, "spline": ids.spline, "fitPointIndex": 0, "active": true, "tangent": [1.0, 0.0, 0.0], "weight": 2.0
        }),
    );
    let handle_id = handle["handleId"].as_u64().expect("handle");
    assert!(handle_id > 0);
    assert_eq!(fx.sketches.spatial_sketches()[0].spline_handles().len(), 1);
    assert_eq!(
        fx.sketches.spatial_sketches()[0].spline_handles()[0].id.0,
        handle_id
    );
}

fn constraint_round_trip(fx: &mut WireFixture, ids: &DrawnIds) {
    // Constraints + deleteConstraint.
    let c_res = fx.cmd(
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        json!({
            "sketchIndex": 0, "kind": "parallelToXAxis", "entities": [ids.l1]
        }),
    );
    assert_eq!(c_res["index"], 0);
    let c_list = fx.query(METHOD_SKETCH3_D_CONSTRAINTS, json!({"sketchIndex": 0}));
    assert_eq!(
        c_list["constraints"].as_array().expect("constraints").len(),
        1
    );
    let _ = fx.cmd(
        METHOD_SKETCH3_D_DELETE_CONSTRAINT,
        json!({
            "sketchIndex": 0, "constraintIndex": 0
        }),
    );
}

fn dimension_round_trip(fx: &mut WireFixture, ids: &DrawnIds) {
    // Dimensions + driveDimension.
    let d_res = fx.cmd(
        METHOD_SKETCH3_D_ADD_DIMENSION,
        json!({
            "sketchIndex": 0, "kind": "lineLength", "entities": [ids.l1], "expression": "50 mm"
        }),
    );
    assert_eq!(d_res["index"], 0);
    let d_list = fx.query(METHOD_SKETCH3_D_DIMENSIONS, json!({"sketchIndex": 0}));
    assert_eq!(d_list["dimensions"].as_array().expect("dims").len(), 1);
    let _ = fx.cmd(
        METHOD_SKETCH3_D_DRIVE_DIMENSION,
        json!({
            "sketchIndex": 0, "dimensionIndex": 0, "expression": "60 mm"
        }),
    );
}

fn add_offset_and_on_face_curves(fx: &mut WireFixture, ids: &DrawnIds) {
    // Surface curves: offset, onFace, projectToSurface, intersection, silhouette.
    let _ = fx.cmd(METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({
            "sketchIndex": 0, "kind": "offset", "sourceEntityId": ids.l1, "normal": [0.0, 0.0, 1.0], "offsetDistance": 1.0
        }),
    );
    let _ = fx.cmd(METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({
            "sketchIndex": 0, "kind": "onFace", "faceRefs": ["xy"], "uv": [0.0, 0.0, 1.0, 0.0, 1.0, 1.0]
        }),
    );
}

fn add_projected_and_intersection_curves(fx: &mut WireFixture, ids: &DrawnIds) {
    let _ = fx.cmd(METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({
            "sketchIndex": 0, "kind": "projectToSurface", "faceRefs": ["xy"], "sourceEntityId": ids.l1
        }),
    );
    let _ = fx.cmd(
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({
            "sketchIndex": 0, "kind": "intersection", "faceRefs": ["xy", "xz"]
        }),
    );
}

fn include_origin_and_2d_refs(fx: &mut WireFixture) {
    // Include origin ref & 2D sketch entity.
    let inc = fx.cmd(
        METHOD_SKETCH3_D_INCLUDE,
        json!({
            "sketchIndex": 0, "refs": ["origin/point/center", "origin/axis/x"]
        }),
    );
    assert_eq!(inc["healthy"], true);

    include_2d_sketch_point(fx);
}

fn include_2d_sketch_point(fx: &mut WireFixture) {
    let mut geom2d = Sketch2D::default();
    let p2d = SketchEntityId(fx.ids.allocate().expect("id"));
    geom2d.add_point(p2d, [1.0, 2.0]).expect("add point");
    let sk2d_id = oblikovati_sketch::DocumentSketchId(fx.ids.allocate().expect("id"));
    fx.sketches
        .add(sk2d_id, "Sketch1", SketchPlane::xy(), geom2d)
        .expect("add 2d");
    let inc2 = fx.cmd(
        METHOD_SKETCH3_D_INCLUDE_SKETCH,
        json!({
            "sketchIndex": 0, "sourceSketchIndex": 0, "entityIDs": [p2d.0]
        }),
    );
    assert_eq!(inc2["healthy"], true);
}

fn transform_and_solve(fx: &mut WireFixture, ids: &DrawnIds) {
    // Transform, solve, status, entities, paths, referenceKey, delete.
    let _ = fx.cmd(
        METHOD_SKETCH3_D_TRANSFORM,
        json!({
            "sketchIndex": 0, "op": "move", "entities": [ids.l1], "vector": [1.0, 0.0, 0.0]
        }),
    );
    let solved = fx.cmd(METHOD_SKETCH3_D_SOLVE, json!({"sketchIndex": 0}));
    assert_eq!(solved["converged"], true);
    let status = fx.query(
        METHOD_SKETCH3_D_CONSTRAINT_STATUS,
        json!({"sketchIndex": 0}),
    );
    assert!(status["variables"].as_i64().expect("vars") > 0);
}

fn query_entities_paths_and_key(fx: &mut WireFixture) {
    let ents = fx.query(METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": 0}));
    assert!(!ents["entities"].as_array().expect("ents").is_empty());
    let paths = fx.query(METHOD_SKETCH3_D_PATHS, json!({"sketchIndex": 0}));
    assert!(paths["paths"].is_array());
    let rkey = fx.query(METHOD_SKETCH3_D_REFERENCE_KEY, json!({"sketchIndex": 0}));
    assert!(
        rkey["referenceKey"]
            .as_str()
            .expect("rkey")
            .contains(":sketch3d:")
    );
}

#[test]
fn sketch3d_profiles_and_region_properties_integrate_closed_loop() {
    let mut fx = WireFixture::new();
    replace_with_triangle_loop(&mut fx);
    let profs = fx.query(METHOD_SKETCH3_D_PROFILES, json!({"sketchIndex": 0}));
    let arr = profs["profiles"].as_array().expect("profiles");
    assert_eq!(arr.len(), 1);
    assert!((arr[0]["area"].as_f64().expect("area") - 6.0).abs() < 1e-6);

    let rp = fx.query(
        METHOD_SKETCH3_D_REGION_PROPERTIES,
        json!({
            "sketchIndex": 0, "profileIndex": 0, "accuracy": "high"
        }),
    );
    assert!((rp["area"].as_f64().expect("area") - 6.0).abs() < 1e-6);
}

/// Replace the only 3D sketch with a closed 4 x 3 right triangle (area 6) of points and lines.
fn replace_with_triangle_loop(fx: &mut WireFixture) {
    let _ = fx.cmd(METHOD_SKETCH3_D_CREATE, json!({}));
    let mut next_id = || SketchEntityId(fx.ids.allocate().expect("id"));
    let (p0, p1, p2) = (next_id(), next_id(), next_id());
    let (l0, l1, l2) = (next_id(), next_id(), next_id());
    let sketch = Sketch3D::from_point_line_coords(
        fx.sketches.spatial_sketches()[0].id(),
        Some("Loop".into()),
        vec![
            (p0, [0.0, 0.0, 0.0]),
            (p1, [4.0, 0.0, 0.0]),
            (p2, [0.0, 3.0, 0.0]),
        ],
        vec![(l0, [p0, p1]), (l1, [p1, p2]), (l2, [p2, p0])],
    )
    .expect("triangle");
    fx.sketches.replace_spatial(sketch).expect("replace");
}

fn point_pos(fx: &WireFixture, id: u64) -> [f64; 3] {
    fx.sketches.spatial_sketches()[0]
        .recipe()
        .points
        .iter()
        .find(|p| p.id.0 == id)
        .expect("point")
        .position
}

fn add_entity_res(
    fx: &mut WireFixture,
    kind: &str,
    points: &[[f64; 3]],
) -> oblikovati_api::wire::AddSketch3DEntityResult {
    serde_json::from_value(fx.cmd(
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({"sketchIndex": 0, "kind": kind, "points": points}),
    ))
    .expect("decode addEntity")
}

fn add_constraint_pair(fx: &mut WireFixture, kind: &str, entities: [u64; 2]) {
    let _ = fx.cmd(
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        json!({"sketchIndex": 0, "kind": kind, "entities": entities}),
    );
}

#[test]
fn wire_spline_and_snapped_line_tangent_solve_aligns_spline_cv() {
    let mut fx = WireFixture::new();
    let _ = fx.cmd(METHOD_SKETCH3_D_CREATE, json!({}));
    let sp_coords = [[-5.0, 0.0, 0.0], [-4.0, 1.5, 0.0], [-3.0, 0.0, 0.0]];
    let sp = add_entity_res(&mut fx, "controlPointSpline", &sp_coords);
    let ln = add_entity_res(&mut fx, "line", &[[-3.0, 0.0, 0.0], [-1.0, 0.0, 0.0]]);
    let (sp_pts, ln_pts) = (sp.point_i_ds.unwrap(), ln.point_i_ds.unwrap());
    assert_ne!(ln_pts[0], sp_pts[2], "must mint fresh point IDs");
    add_constraint_pair(&mut fx, "coincident", [ln_pts[0], sp_pts[2]]);
    add_constraint_pair(&mut fx, "tangent", [sp.entity_id, ln.entity_id]);
    let solved = fx.cmd(METHOD_SKETCH3_D_SOLVE, json!({"sketchIndex": 0}));
    assert_eq!(solved["converged"], true);
    assert!(point_pos(&fx, sp_pts[1])[1].abs() < 1e-6);
}

#[test]
fn wire_circle_supports_major_axis_transform_dim_paths_and_surface_offset() {
    let mut fx = WireFixture::new();
    let _ = fx.cmd(METHOD_SKETCH3_D_CREATE, json!({}));
    let c = fx.cmd(
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({"sketchIndex": 0, "kind": "circle", "points": [[1.0, 2.0, 0.0]], "radius": "3 cm", "axis": [0.0, 0.0, 1.0], "majorAxis": [0.0, 1.0, 0.5]}),
    );
    let cid = c["entityId"].as_u64().expect("circle id");
    let ents = fx.query(METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": 0}));
    assert_eq!(ents["entities"][0]["points"].as_array().unwrap().len(), 3);
    let dof = fx.query(METHOD_SKETCH3_D_GET, json!({"sketchIndex": 0}));
    assert_eq!(dof["dof"].as_i64(), Some(4));
    let _ = fx.cmd(
        METHOD_SKETCH3_D_ADD_DIMENSION,
        json!({"sketchIndex": 0, "kind": "radius", "entities": [cid], "expression": "40 mm"}),
    );
    let _ = fx.cmd(
        METHOD_SKETCH3_D_TRANSFORM,
        json!({"sketchIndex": 0, "op": "move", "entities": [cid], "vector": [2.0, 0.0, 0.0]}),
    );
    let paths = fx.query(METHOD_SKETCH3_D_PATHS, json!({"sketchIndex": 0}));
    assert_eq!(paths["paths"].as_array().unwrap().len(), 1);
    let off = fx.cmd(
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({"sketchIndex": 0, "kind": "offset", "sourceEntityId": cid, "offsetDistance": 1.0}),
    );
    assert_eq!(off["healthy"], true);
    let _ = fx.cmd(
        METHOD_SKETCH3_D_TRANSFORM,
        json!({"sketchIndex": 0, "op": "delete", "entities": [cid]}),
    );
    assert_eq!(fx.sketches.spatial_sketches()[0].circles().len(), 1);
}
