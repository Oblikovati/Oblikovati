// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part Cucumber steps verifying Martensite B-Rep extrusion, exact
//! analytic volume/area, and per-face analytic surface/normal/loop invariants via `oblikovati-api`.

use crate::{
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    wire::{
        AddConstraintArgs, AddFeatureArgs, AddSketchEntityArgs, BodyFaceGeometryArgs,
        BodyPhysicalPropertiesArgs, CreateSketchArgs,
    },
};
use serde_json::{Value, json};

const ANALYTIC_VOLUME_TOL_CM3: f64 = 1.0e-5; // tol:metric
const ANALYTIC_AREA_TOL_CM2: f64 = 1.0e-5; // tol:metric
const UNIT_NORMAL_TOL: f64 = 1.0e-6; // tol:unit_normal

#[given(expr = "{string} is open in the part modeling workspace")]
fn given_part_open_in_workspace(world: &mut BddWorld, relative: String) {
    open_pinned_in_live_window(world, &relative);
}

#[when("the user starts a sketch on the vertical origin plane")]
fn when_start_vertical_origin_sketch(world: &mut BddWorld) {
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)");
    world.sketch.active_sketch_index = Some(reply.sketch_index);
}

#[when("the user draws a closed rectangular profile and finishes the sketch")]
fn when_draw_closed_rectangular_profile(world: &mut BddWorld) {
    let sid = world.sketch.active_sketch_index.expect("active sketch");
    let segs = [
        ([0.0, 0.0], [10.0, 0.0]),
        ([10.0, 0.0], [10.0, 10.0]),
        ([10.0, 10.0], [0.0, 10.0]),
        ([0.0, 10.0], [0.0, 0.0]),
    ];
    let pts: Vec<[u64; 2]> = segs
        .into_iter()
        .map(|(p0, p1)| add_sketch_line(world, sid, p0, p1))
        .collect();
    constrain_rectangle_corners(world, sid, &pts);
    world.sketch.entity_count = 4;
}

fn constrain_rectangle_corners(world: &BddWorld, sid: i64, pts: &[[u64; 2]]) {
    let client = world.client().expect("wire client");
    for i in 0..pts.len() {
        let next = (i + 1) % pts.len();
        if pts[i][1] == 0 || pts[next][0] == 0 || pts[i][1] == pts[next][0] {
            continue;
        }
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: sid,
                kind: "coincident".into(),
                entities: Some(vec![pts[i][1], pts[next][0]]),
                ..Default::default()
            })
            .expect("coincident rectangle corner");
    }
}

#[when(expr = "the user accepts Extrude with Distance A {int} mm and zero taper")]
fn when_accept_extrude_distance(world: &mut BddWorld, distance_mm: i64) {
    let sid = world.sketch.active_sketch_index.expect("active sketch");
    let dist = format!("{distance_mm} mm");
    let args = JsonValue::parse(&json!({"sketchIndex": sid, "distance": dist}).to_string())
        .expect("extrude args");
    let reply = world
        .client()
        .expect("wire client")
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args,
        })
        .expect("features.add(extrude) should succeed");
    let val: Value = serde_json::to_value(&reply).unwrap_or(Value::Null);
    world.part.last_feature_id = val["id"].as_i64().or_else(|| val["feature"]["id"].as_i64());
}

#[then("Solid1 is available as the source for sketch projection observations")]
fn then_solid1_available_with_analytic_faces(world: &mut BddWorld) {
    verify_prism_physical_properties(world, 1.0, 6.0);
    verify_prism_topology_and_per_face_geometry(world);
    capture_and_verify_vulkan_frame(world, "solid-model-extrude");
}

fn add_sketch_line(world: &BddWorld, sid: i64, p0: [f64; 2], p1: [f64; 2]) -> [u64; 2] {
    let reply = world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "line".into(),
            points: Some(vec![Some(vec![p0[0], p0[1]]), Some(vec![p1[0], p1[1]])]),
            ..Default::default()
        })
        .expect("sketch.addEntity(line)");
    let pts = reply.point_i_ds.as_deref().unwrap_or(&[]);
    [
        pts.first().copied().unwrap_or(0),
        pts.get(1).copied().unwrap_or(0),
    ]
}

fn verify_prism_physical_properties(world: &mut BddWorld, expected_vol: f64, expected_area: f64) {
    let (vol, area) = fetch_primary_body_vol_area_cm(world);
    world.part.last_volume_cm3 = Some(vol);
    world.part.last_area_cm2 = Some(area);
    assert!(
        (vol - expected_vol).abs() < ANALYTIC_VOLUME_TOL_CM3,
        "vol {vol} != {expected_vol}"
    );
    assert!(
        (area - expected_area).abs() < ANALYTIC_AREA_TOL_CM2,
        "area {area} != {expected_area}"
    );
}

fn fetch_primary_body_vol_area_cm(world: &BddWorld) -> (f64, f64) {
    let args = BodyPhysicalPropertiesArgs {
        body_index: 0,
        ..Default::default()
    };
    let props = world
        .client()
        .expect("wire client")
        .body()
        .physical_properties(&args)
        .expect("body.physicalProps");
    (props.volume_mm3 / 1000.0, props.surface_area_mm2 / 100.0)
}

fn verify_prism_topology_and_per_face_geometry(world: &mut BddWorld) {
    let solid = fetch_primary_solid_info(world);
    assert_eq!(
        (solid.faces, solid.edges, solid.vertices, solid.shells),
        (6, 12, 8, 1)
    );
    let face_keys = collect_first_body_face_keys(world);
    assert_eq!(face_keys.len(), 6, "expected 6 persistent face keys");
    verify_all_faces_planar_analytic(world, &face_keys);
}

fn fetch_primary_solid_info(world: &BddWorld) -> oblikovati_api::wire::BodyInfo {
    world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .expect("Solid1")
}

fn collect_first_body_face_keys(world: &BddWorld) -> Vec<String> {
    let keys = world
        .client()
        .expect("wire client")
        .model()
        .reference_keys()
        .expect("model.referenceKeys");
    keys.bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .and_then(|b| b.faces)
        .unwrap_or_default()
        .into_iter()
        .map(|f| f.key)
        .collect()
}

fn verify_all_faces_planar_analytic(world: &mut BddWorld, face_keys: &[String]) {
    assert!(!face_keys.is_empty(), "expected at least one planar face");
    for face_key in face_keys {
        verify_single_planar_face(world, face_key);
    }
}

fn verify_single_planar_face(world: &BddWorld, face_key: &str) {
    let geom = fetch_face_geometry(world, face_key);
    assert_eq!(
        geom.surface.kind, "plane",
        "expected planar face for {face_key}"
    );
    assert_unit_normal(geom.surface.normal.as_deref().expect("plane normal"));
    assert!(
        geom.loops.as_ref().is_some_and(|l| !l.is_empty()),
        "expected trim loop"
    );
}

fn fetch_face_geometry(
    world: &BddWorld,
    face_key: &str,
) -> oblikovati_api::wire::BodyFaceGeometryResult {
    world
        .client()
        .expect("wire client")
        .body()
        .face_geometry(&BodyFaceGeometryArgs {
            body_index: 0,
            face_key: face_key.to_owned(),
            ..Default::default()
        })
        .expect("body.faceGeometry should succeed")
}

fn assert_unit_normal(n: &[f64]) {
    assert_eq!(n.len(), 3, "expected 3D normal vector");
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    assert!(
        (len - 1.0).abs() < UNIT_NORMAL_TOL,
        "expected unit normal length 1.0, got {len}"
    );
}
