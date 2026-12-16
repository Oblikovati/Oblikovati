// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box `#4298` Wave-5 replacements for Solid-Model acceptance checks:
//! - `projection_fixture_creates_a_visible_source_solid`
//! - `sketch_edit_latency_after_three_features_cucumber_scenario`
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    client::Client,
    json::{EmptyObject, JsonValue},
    wire::{
        AddFeatureArgs, AddSketchEntityArgs, BodyFaceGeometryArgs, BodyPhysicalPropertiesArgs,
        CreateDocumentArgs, CreateSketchArgs, EditFeatureArgs, ModelHealthArgs, ValidateBodyArgs,
    },
};
use oblikovati_bdd::{AppProcess, LaunchMode, WireCaller};
use serde_json::json;
use std::time::{Duration, Instant};

const RECT_W_MM: f64 = 40.0;
const RECT_H_MM: f64 = 30.0;
const EXTRUDE_DEPTH_MM: f64 = 20.0;
const VOLUME_TOL_MM3: f64 = 1.0e-1; // tol:metric
const AREA_TOL_MM2: f64 = 1.0e-1; // tol:metric
const MAX_EDIT_LATENCY: Duration = Duration::from_secs(5);

#[test]
fn projection_fixture_creates_a_visible_source_solid() {
    let proc = spawn_live_desktop();
    let client = proc.client();
    create_part_doc(&client, "ProjectionSourceSolid");
    let sid = create_rect_sketch(&client, "xy", RECT_W_MM, RECT_H_MM);
    let _fid = add_feature(
        &client,
        "extrude",
        json!({ "sketchIndex": sid, "distance": format!("{EXTRUDE_DEPTH_MM} mm") }),
    );
    assert_visible_planar_source_solid(&client);
}

#[test]
fn sketch_edit_latency_after_three_features_cucumber_scenario() {
    let proc = spawn_live_desktop();
    let client = proc.client();
    create_part_doc(&client, "ThreeFeatureLatency");
    let base_id = build_three_feature_part(&client);
    let before = body_volume_mm3(&client);
    let edit_args =
        JsonValue::parse(&json!({ "distance": "25 mm" }).to_string()).expect("encode edit args");
    let started = Instant::now();
    client
        .features()
        .edit(&EditFeatureArgs {
            id: base_id as u64,
            args: edit_args,
            ..Default::default()
        })
        .expect("features.edit(base extrude)");
    let elapsed = started.elapsed();
    let after = body_volume_mm3(&client);
    assert!(
        elapsed <= MAX_EDIT_LATENCY,
        "recompute after 3 features took {elapsed:?}, limit {MAX_EDIT_LATENCY:?}"
    );
    assert!(
        after > before,
        "expected volume increase after edit: before={before} after={after}"
    );
    assert_model_healthy(&client);
}

fn spawn_live_desktop() -> AppProcess {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::LiveWindowTcp,
        &[],
        &[
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
            ("WAYLAND_DISPLAY", ""),
            ("WINIT_UNIX_BACKEND", "x11"),
        ],
    )
    .expect("spawn live oblikovati desktop window");
    #[cfg(target_os = "linux")]
    {
        let win = proc
            .wait_for_os_window(150)
            .expect("mapped live X11 window");
        assert!(win.bounds[2] >= 640 && win.bounds[3] >= 400);
    }
    proc
}

fn create_part_doc(client: &Client<&WireCaller>, name: &str) {
    let part = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: name.into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
    assert!(part.id > 0);
}

fn create_rect_sketch(client: &Client<&WireCaller>, plane: &str, w: f64, h: f64) -> i64 {
    let sid = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane.into(),
            ..Default::default()
        })
        .expect("sketch.create")
        .sketch_index;
    let segs = [
        ([0.0, 0.0], [w, 0.0]),
        ([w, 0.0], [w, h]),
        ([w, h], [0.0, h]),
        ([0.0, h], [0.0, 0.0]),
    ];
    for (p0, p1) in segs {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sid,
                kind: "line".into(),
                points: Some(vec![Some(vec![p0[0], p0[1]]), Some(vec![p1[0], p1[1]])]),
                ..Default::default()
            })
            .expect("sketch.addEntity(line)");
    }
    sid
}

fn add_feature(client: &Client<&WireCaller>, kind: &str, params: serde_json::Value) -> i64 {
    let args = JsonValue::parse(&params.to_string()).expect("encode feature args");
    let reply = client
        .features()
        .add(&AddFeatureArgs {
            kind: kind.into(),
            args,
        })
        .unwrap_or_else(|e| panic!("features.add({kind}) failed: {e}"));
    let val: serde_json::Value = serde_json::to_value(&reply).expect("decode feature reply");
    val["id"]
        .as_i64()
        .or_else(|| val["feature"]["id"].as_i64())
        .expect("feature id")
}

fn build_three_feature_part(client: &Client<&WireCaller>) -> i64 {
    let s1 = create_rect_sketch(client, "xy", 30.0, 20.0);
    let f1 = add_feature(
        client,
        "extrude",
        json!({ "sketchIndex": s1, "distance": "15 mm" }),
    );
    let s2 = create_rect_sketch(client, "xy", 10.0, 10.0);
    let _f2 = add_feature(
        client,
        "extrude",
        json!({ "sketchIndex": s2, "distance": "20 mm", "operation": "join" }),
    );
    let s3 = create_rect_sketch(client, "xy", 5.0, 5.0);
    let _f3 = add_feature(
        client,
        "extrude",
        json!({ "sketchIndex": s3, "distance": "25 mm", "operation": "join" }),
    );
    f1
}

fn assert_visible_planar_source_solid(client: &Client<&WireCaller>) {
    let bodies = client
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert_eq!(bodies.len(), 1, "expected 1 visible source solid");
    assert!(bodies[0].visible && bodies[0].solid);
    assert_eq!(bodies[0].faces, 6);
    assert_eq!(bodies[0].edges, 12);
    let valid = client
        .body()
        .validate(&ValidateBodyArgs {
            body_index: 0,
            check_level: 1,
        })
        .expect("body.validate");
    assert!(valid.valid);
    assert_expected_box_metrics(client);
    assert_all_faces_planar(client);
}

fn assert_expected_box_metrics(client: &Client<&WireCaller>) {
    let props = client
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProperties");
    let expected_vol = RECT_W_MM * RECT_H_MM * EXTRUDE_DEPTH_MM;
    let expected_area =
        2.0 * (RECT_W_MM * RECT_H_MM + RECT_W_MM * EXTRUDE_DEPTH_MM + RECT_H_MM * EXTRUDE_DEPTH_MM);
    assert!((props.volume_mm3 - expected_vol).abs() <= VOLUME_TOL_MM3);
    assert!((props.surface_area_mm2 - expected_area).abs() <= AREA_TOL_MM2);
}

fn assert_all_faces_planar(client: &Client<&WireCaller>) {
    let keys = client
        .model()
        .reference_keys()
        .expect("model.referenceKeys")
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .and_then(|b| b.faces)
        .unwrap_or_default();
    assert_eq!(keys.len(), 6);
    for face in keys {
        let geom = client
            .body()
            .face_geometry(&BodyFaceGeometryArgs {
                body_index: 0,
                face_key: face.key,
                ..Default::default()
            })
            .expect("body.faceGeometry");
        assert_eq!(geom.surface.kind, "plane");
    }
}

fn body_volume_mm3(client: &Client<&WireCaller>) -> f64 {
    client
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProperties")
        .volume_mm3
}

fn assert_model_healthy(client: &Client<&WireCaller>) {
    let health = client
        .analysis()
        .model_health(&ModelHealthArgs::default())
        .expect("analysis.modelHealth");
    assert_eq!(health.sick_count, 0, "expected 0 sick features: {health:?}");
}
