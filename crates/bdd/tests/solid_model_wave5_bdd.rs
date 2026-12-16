// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box `#4298` Wave-5 replacements for Solid-Model acceptance checks:
//! - `projection_fixture_creates_a_visible_source_solid`
//! - `sketch_edit_latency_after_three_features_cucumber_scenario` (#4210)
//! - `long_feature_history_fifty_cuts_cucumber_scenario` (#4211)
//! - `extrude_tangent_arc_loop_cucumber_scenario` (#4209)
//! - `extrude_two_arc_two_line_profile_cucumber_scenario` (#4212)
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

mod solid_model_wave5;

use oblikovati_api::{
    client::Client,
    wire::{BodyFaceGeometryArgs, BodyPhysicalPropertiesArgs, CreateSketchArgs, ValidateBodyArgs},
};
use oblikovati_bdd::WireCaller;
use serde_json::json;
use solid_model_wave5::{
    add_constraint, add_feature, add_line_mm, create_part_doc, list_bodies, spawn_live_desktop,
};

const RECT_W_MM: f64 = 40.0;
const RECT_H_MM: f64 = 30.0;
const EXTRUDE_DEPTH_MM: f64 = 20.0;
const VOLUME_TOL_MM3: f64 = 1.0e-1; // tol:metric
const AREA_TOL_MM2: f64 = 1.0e-1; // tol:metric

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
    solid_model_wave5::sketch_edit_latency::run();
}

#[test]
fn long_feature_history_fifty_cuts_cucumber_scenario() {
    solid_model_wave5::long_feature_history::run();
}

#[test]
fn extrude_tangent_arc_loop_cucumber_scenario() {
    solid_model_wave5::tangent_arc_loop::run();
}

#[test]
fn extrude_two_arc_two_line_profile_cucumber_scenario() {
    solid_model_wave5::two_arc_two_line_profile::run();
}

fn create_rect_sketch(client: &Client<&WireCaller>, plane: &str, w: f64, h: f64) -> i64 {
    let args = CreateSketchArgs {
        plane: plane.into(),
        ..Default::default()
    };
    let sid = client
        .sketch()
        .create(&args)
        .expect("sketch.create")
        .sketch_index;
    draw_constrained_rect(client, sid, w, h);
    sid
}

fn draw_constrained_rect(client: &Client<&WireCaller>, sid: i64, w: f64, h: f64) {
    let segs = [
        ([0.0, 0.0], [w, 0.0]),
        ([w, 0.0], [w, h]),
        ([w, h], [0.0, h]),
        ([0.0, h], [0.0, 0.0]),
    ];
    let pts: Vec<[u64; 2]> = segs
        .into_iter()
        .map(|(a, b)| add_line_mm(client, sid, a, b).1)
        .collect();
    for i in 0..4 {
        add_constraint(client, sid, "coincident", &[pts[i][1], pts[(i + 1) % 4][0]]);
    }
}

fn assert_visible_planar_source_solid(client: &Client<&WireCaller>) {
    let bodies = list_bodies(client);
    assert_eq!(bodies.len(), 1, "expected 1 visible source solid");
    assert!(bodies[0].visible && bodies[0].solid);
    assert_eq!((bodies[0].faces, bodies[0].edges), (6, 12));
    validate_body_zero(client);
    assert_expected_box_metrics(client);
    assert_all_faces_planar(client);
}

fn validate_body_zero(client: &Client<&WireCaller>) {
    let valid = client
        .body()
        .validate(&ValidateBodyArgs {
            body_index: 0,
            check_level: 1,
        })
        .expect("body.validate");
    assert!(valid.valid);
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
    let face_keys = first_body_face_keys(client);
    assert_eq!(face_keys.len(), 6);
    for face_key in face_keys {
        assert_face_is_plane(client, face_key);
    }
}

fn first_body_face_keys(client: &Client<&WireCaller>) -> Vec<String> {
    client
        .model()
        .reference_keys()
        .expect("model.referenceKeys")
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .and_then(|b| b.faces)
        .unwrap_or_default()
        .into_iter()
        .map(|f| f.key)
        .collect()
}

fn assert_face_is_plane(client: &Client<&WireCaller>, face_key: String) {
    let geom = client
        .body()
        .face_geometry(&BodyFaceGeometryArgs {
            body_index: 0,
            face_key,
            ..Default::default()
        })
        .expect("body.faceGeometry");
    assert_eq!(geom.surface.kind, "plane");
}
