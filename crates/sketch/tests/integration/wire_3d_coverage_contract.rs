// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 wire contract tests for 3D `Sketch3D` dispatch surfaces.

use oblikovati_api::wire::*;
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{DocumentSketches, Sketch3D, SketchEntityId};
use serde_json::{Value, json};

struct WireEnv3D {
    sk: DocumentSketches,
    ids: RecipeIdAllocator,
    params: ParameterSheet,
}

fn new_env3d() -> WireEnv3D {
    WireEnv3D {
        sk: DocumentSketches::default(),
        ids: RecipeIdAllocator::default(),
        params: ParameterSheet::new(UnitsOfMeasure::default()),
    }
}

fn cmd3d(e: &mut WireEnv3D, method: &str, body: Value) -> Value {
    let raw = serde_json::to_vec(&body).expect("encode 3d cmd");
    let out = Sketch3D::dispatch_wire_command(&mut e.sk, &e.params, &mut e.ids, method, &raw)
        .unwrap_or_else(|err| panic!("3d {method} failed: {err}"));
    serde_json::from_slice(&out).expect("decode 3d cmd")
}

fn err3d(e: &mut WireEnv3D, method: &str, body: Value) -> String {
    let raw = serde_json::to_vec(&body).expect("encode 3d cmd");
    Sketch3D::dispatch_wire_command(&mut e.sk, &e.params, &mut e.ids, method, &raw)
        .expect_err("expected 3d wire error")
        .0
}

fn qry3d(e: &WireEnv3D, method: &str, body: Value) -> Value {
    let raw = serde_json::to_vec(&body).expect("encode 3d query");
    let out = Sketch3D::dispatch_wire_query(&e.sk, "doc-cov", method, &raw)
        .unwrap_or_else(|err| panic!("3d {method} query failed: {err}"));
    serde_json::from_slice(&out).expect("decode 3d query")
}

fn add_ent3d(e: &mut WireEnv3D, body: Value) -> u64 {
    let res = cmd3d(e, METHOD_SKETCH3_D_ADD_ENTITY, body);
    let id = res["entityId"].as_u64().expect("3d entityId");
    assert!(id > 0);
    id
}

fn init_spatial_corner(e: &mut WireEnv3D) -> [u64; 5] {
    let created = cmd3d(e, METHOD_SKETCH3_D_CREATE, json!({"name": "SpatialCov"}));
    assert_eq!(created["sketchIndex"], 0);
    let [p0, p1, p2, l0, l1] =
        std::array::from_fn(|_| SketchEntityId(e.ids.allocate().expect("3d id")));
    let pts = [
        (p0, [0.0, 0.0, 0.0]),
        (p1, [4.0, 0.0, 0.0]),
        (p2, [4.0, 3.0, 0.0]),
    ];
    let lines = [(l0, [p0, p1]), (l1, [p1, p2])];
    let sk_id = e.sk.spatial_sketches()[0].id();
    let sk = Sketch3D::from_point_line_coords(sk_id, Some("S3".into()), pts, lines)
        .expect("seed 3d corner");
    e.sk.replace_spatial(sk).expect("replace 3d");
    [p0.0, p1.0, p2.0, l0.0, l1.0]
}

fn seed_spatial_entities(e: &mut WireEnv3D) -> ([u64; 9], u64) {
    let pt1 = add_ent3d(
        e,
        json!({"sketchIndex": 0, "kind": "point", "points": [[1.0, 2.0, 3.0]]}),
    );
    let pt2 = add_ent3d(
        e,
        json!({"sketchIndex": 0, "kind": "point", "points": [[2.0, 3.0, 4.0]]}),
    );
    let lp = add_ent3d(
        e,
        json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 2.0, 0.0], [3.0, 3.0, 1.0]]}),
    );
    let lq = add_ent3d(
        e,
        json!({"sketchIndex": 0, "kind": "line", "points": [[1.0, 4.0, 0.0], [2.0, 7.0, 1.0]]}),
    );
    let lc = add_ent3d(
        e,
        json!({"sketchIndex": 0, "kind": "line", "points": [[6.0, 1.0, 1.0], [9.0, 2.0, 1.0]]}),
    );
    let la = add_ent3d(
        e,
        json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0, 1.0], [0.0, 5.0, 1.0]]}),
    );
    let (ar, sp, cs, hx) = seed_spatial_curves(e);
    ([pt1, pt2, lp, lq, lc, la, ar, sp, cs], hx)
}

fn seed_spatial_curves(e: &mut WireEnv3D) -> (u64, u64, u64, u64) {
    let ar = add_ent3d(
        e,
        json!({"sketchIndex": 0, "kind": "arc", "points": [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]]}),
    );
    let sp = add_ent3d(
        e,
        json!({"sketchIndex": 0, "kind": "spline", "points": [[0.0, 0.0, 0.0], [1.0, 2.0, 0.0], [3.0, 1.0, 0.0]]}),
    );
    let cs = add_ent3d(
        e,
        json!({"sketchIndex": 0, "kind": "controlPointSpline", "points": [[0.0, 1.0, 0.0], [1.0, 3.0, 0.0], [2.0, 1.0, 0.0]]}),
    );
    let hx = add_ent3d(
        e,
        json!({"sketchIndex": 0, "kind": "helical", "mode": "pitchHeight", "points": [[0.0, 0.0, 0.0]], "radius": "10 mm", "pitch": "5 mm", "height": "15 mm"}),
    );
    let eq = add_ent3d(
        e,
        json!({"sketchIndex": 0, "kind": "equationCurve", "coordinateSystem": "cylindrical", "xExpr": "2", "yExpr": "t", "zExpr": "t", "t0": 0.0, "t1": 1.0}),
    );
    assert!(eq > 0);
    (ar, sp, cs, hx)
}

fn add_c3d(e: &mut WireEnv3D, kind: &str, entities: &[u64]) {
    let req = json!({"sketchIndex": 0, "kind": kind, "entities": entities, "faceRef": "xz"});
    let res = cmd3d(e, METHOD_SKETCH3_D_ADD_CONSTRAINT, req);
    assert_eq!(res["kind"], kind);
}

fn del_c3d(e: &mut WireEnv3D, idx: i64) {
    let req = json!({"sketchIndex": 0, "constraintIndex": idx});
    let res = cmd3d(e, METHOD_SKETCH3_D_DELETE_CONSTRAINT, req);
    assert_eq!(res["ok"], true);
}

fn assert_spatial_constraints(e: &mut WireEnv3D, base: [u64; 5], ents: [u64; 9]) {
    let ([p0, _, _, l0, l1], [pt1, pt2, lp, lq, lc, la, _, sp, cs]) = (base, ents);
    for (k, ids) in [
        ("coincident", &[pt1, l0][..]),
        ("ground", &[p0]),
        ("collinear", &[l0, lc]),
        ("equal", &[l0, lp]),
        ("parallel", &[l0, lp]),
        ("perpendicular", &[l0, lq]),
        ("tangent", &[l0, sp]),
        ("smooth", &[cs, l1]),
        ("onFace", &[pt2]),
    ] {
        add_c3d(e, k, ids);
    }
    add_c3d(e, "parallelToXAxis", &[l0]);
    for ax in [
        "parallelToYAxis",
        "parallelToZAxis",
        "parallelToXYPlane",
        "parallelToYZPlane",
        "parallelToXZPlane",
    ] {
        add_c3d(e, ax, &[la]);
    }
    verify_and_trim_constraints(e, l0, l1, cs);
}

fn verify_and_trim_constraints(e: &mut WireEnv3D, l0: u64, l1: u64, cs: u64) {
    let listed = qry3d(e, METHOD_SKETCH3_D_CONSTRAINTS, json!({"sketchIndex": 0}));
    assert_eq!(
        listed["constraints"]
            .as_array()
            .expect("3d constraints")
            .len(),
        15
    );
    for idx in [14, 6, 5, 4, 3] {
        del_c3d(e, idx);
    }
    add_c3d(e, "smooth", &[cs, l1]);
    assert!(
        err3d(
            e,
            METHOD_SKETCH3_D_ADD_CONSTRAINT,
            json!({"sketchIndex": 0, "kind": "tangent", "entities": [l0, l1]}),
        )
        .contains("spline")
    );
    assert!(
        err3d(
            e,
            METHOD_SKETCH3_D_DELETE_CONSTRAINT,
            json!({"sketchIndex": 0, "constraintIndex": 99}),
        )
        .contains("range")
    );
}

fn assert_spatial_dimensions_and_solve(e: &mut WireEnv3D, base: [u64; 5], ents: [u64; 9]) {
    let ([_, _, _, l0, l1], [_, _, lp, _, _, _, ar, _, _]) = (base, ents);
    let (m_add, m_drv) = (
        METHOD_SKETCH3_D_ADD_DIMENSION,
        METHOD_SKETCH3_D_DRIVE_DIMENSION,
    );
    let d0 = cmd3d(
        e,
        m_add,
        json!({"sketchIndex": 0, "kind": "lineLength", "entities": [l0], "expression": "50 mm"}),
    );
    let d1 = cmd3d(
        e,
        m_add,
        json!({"sketchIndex": 0, "kind": "radius", "entities": [ar], "expression": "25 mm"}),
    );
    let d2 = cmd3d(
        e,
        m_add,
        json!({"sketchIndex": 0, "kind": "twoLineAngle", "entities": [l0, l1], "expression": "60 deg"}),
    );
    assert_eq!(
        (
            d0["index"].as_i64(),
            d1["index"].as_i64(),
            d2["index"].as_i64()
        ),
        (Some(0), Some(1), Some(2))
    );
    drive_and_solve_spatial_dims(e, m_add, m_drv, l0, l1, lp);
}

fn drive_and_solve_spatial_dims(
    e: &mut WireEnv3D,
    m_add: &str,
    m_drv: &str,
    l0: u64,
    l1: u64,
    lp: u64,
) {
    let dims = qry3d(e, METHOD_SKETCH3_D_DIMENSIONS, json!({"sketchIndex": 0}));
    assert_eq!(dims["dimensions"].as_array().expect("3d dims").len(), 3);
    let r1 = cmd3d(
        e,
        m_drv,
        json!({"sketchIndex": 0, "dimensionIndex": 1, "expression": "30 mm"}),
    );
    let r2 = cmd3d(
        e,
        m_drv,
        json!({"sketchIndex": 0, "dimensionIndex": 2, "setDriven": true, "driven": true, "expression": "75 deg"}),
    );
    let r3 = cmd3d(
        e,
        m_drv,
        json!({"sketchIndex": 0, "dimensionIndex": 2, "setDriven": true, "driven": false, "expression": "70 deg"}),
    );
    assert!(r1["ok"] == true && r2["ok"] == true && r3["ok"] == true);
    assert!(err3d(e, m_add, json!({"sketchIndex": 0, "kind": "twoLineAngle", "entities": [l0, lp], "expression": "45 deg"})).contains("vertex"));
    assert!(err3d(e, m_add, json!({"sketchIndex": 0, "kind": "twoLineAngle", "entities": [l0, l1], "expression": "185 deg"})).contains("180"));
    let solved = cmd3d(e, METHOD_SKETCH3_D_SOLVE, json!({"sketchIndex": 0}));
    assert_eq!(solved["converged"], true);
}

fn assert_spatial_host_curves(e: &mut WireEnv3D, l0: u64, sp: u64, hx: u64) {
    let eh = cmd3d(
        e,
        METHOD_SKETCH3_D_EDIT_HELIX,
        json!({"sketchIndex": 0, "entity": hx, "mode": "pitchHeight", "height": "24 mm", "taper": "5 deg", "clockwise": true, "startAngle": "30 deg"}),
    );
    let sh1 = cmd3d(
        e,
        METHOD_SKETCH3_D_SET_SPLINE_HANDLE,
        json!({"sketchIndex": 0, "spline": sp, "fitPointIndex": 0, "active": true, "tangent": [0.0, 1.0, 0.0], "weight": 1.5}),
    );
    let sh2 = cmd3d(
        e,
        METHOD_SKETCH3_D_SET_SPLINE_HANDLE,
        json!({"sketchIndex": 0, "spline": sp, "fitPointIndex": 0, "active": false}),
    );
    let sc1 = cmd3d(
        e,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({"sketchIndex": 0, "kind": "projectToSurface", "faceRefs": ["xy"], "sourceEntityId": l0, "projectionType": "alongVector", "projectDirection": [0.0, 0.0, -1.0]}),
    );
    let sc2 = cmd3d(
        e,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        json!({"sketchIndex": 0, "kind": "projectToSurface", "faceRefs": ["xy"], "sourceEntityId": l0, "projectionType": "wrap", "wrapPlaneRef": "xy"}),
    );
    let inc = dispatch_host_includes(e);
    assert!(
        eh["clockwise"] == true
            && sh1["handleId"].as_u64() > Some(0)
            && sh2["handleId"].as_u64().unwrap_or(0) == 0
    );
    assert!(sc1["healthy"] == true && sc2["healthy"] == true && !inc.is_empty());
}

fn dispatch_host_includes(e: &mut WireEnv3D) -> Vec<u8> {
    let bodies = [(
        "B1".into(),
        vec![(
            b"f0".to_vec(),
            [0.0, 0.0, 1.0],
            vec![[[0.0, 0.0, 1.0], [2.0, 0.0, 1.0]]],
        )],
    )];
    let planes = [(
        vec!["WP1".into()],
        2_usize,
        [
            [0.0, 0.0, 2.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ],
    )];
    let pts = [(vec!["WPT1".into()], [5.0, 6.0, 7.0])];
    let segs = [(vec!["WAX1".into()], [[0.0, 0.0, 0.0], [0.0, 0.0, 4.0]])];
    let inc_raw = serde_json::to_vec(
        &json!({"sketchIndex": 0, "refs": ["WPT1", "WAX1", "origin/axis/y", "edge:0", "vertex:0", "missing"]}),
    )
    .unwrap();
    Sketch3D::dispatch_wire_command_with_host(
        &mut e.sk,
        &e.params,
        &mut e.ids,
        (&bodies, &planes, &pts, &segs),
        METHOD_SKETCH3_D_INCLUDE,
        &inc_raw,
    )
    .unwrap()
}

fn assert_spatial_transforms(e: &mut WireEnv3D, ents: [u64; 9], hx: u64) {
    let [pt1, _, lp, lq, lc, _, ar, sp, cs] = ents;
    let m_tf = METHOD_SKETCH3_D_TRANSFORM;
    let cp = cmd3d(
        e,
        m_tf,
        json!({"sketchIndex": 0, "op": "copy", "entities": [pt1, lp], "vector": [2.0, 1.0, 0.0]}),
    );
    let rot = cmd3d(
        e,
        m_tf,
        json!({"sketchIndex": 0, "op": "rotate", "entities": [lq, ar, sp], "center": [0.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0], "angle": "90 deg"}),
    );
    let mv = cmd3d(
        e,
        m_tf,
        json!({"sketchIndex": 0, "op": "move", "entities": [hx], "vector": [0.0, 0.0, 2.0]}),
    );
    let ents_q = qry3d(e, METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": 0}));
    let dl = cmd3d(
        e,
        m_tf,
        json!({"sketchIndex": 0, "op": "delete", "entities": [lc, cs, hx]}),
    );
    assert!(
        cp["created"].as_array().unwrap().len() == 2
            && rot["entityCount"].as_i64() > dl["entityCount"].as_i64()
    );
    assert!(mv["entityCount"].is_i64() && !ents_q["entities"].as_array().unwrap().is_empty());
    assert!(
        err3d(
            e,
            m_tf,
            json!({"sketchIndex": 0, "op": "scale", "entities": [pt1]})
        )
        .contains("unknown op")
    );
    assert!(
        err3d(
            e,
            m_tf,
            json!({"sketchIndex": 0, "op": "delete", "entities": [999_999]})
        )
        .contains("999999")
    );
}

#[test]
fn sketch3d_constraints_dimensions_transforms_and_host_contract() {
    let mut e = new_env3d();
    let base = init_spatial_corner(&mut e);
    let (ents, hx) = seed_spatial_entities(&mut e);
    assert_spatial_constraints(&mut e, base, ents);
    assert_spatial_dimensions_and_solve(&mut e, base, ents);
    assert_spatial_host_curves(&mut e, base[3], ents[7], hx);
    assert_spatial_transforms(&mut e, ents, hx);
}
