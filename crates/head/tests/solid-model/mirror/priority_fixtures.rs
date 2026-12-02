// SPDX-License-Identifier: GPL-2.0-only
//! Programmatic Metric (mm) part fixtures and analytic assertions for priority Mirror scenarios (#4228).
use super::super::super::*;
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs, CreateWorkPlaneArgs},
};
use oblikovati_gui::GuiTemplateKind;
use oblikovati_model::feature::FeatureEvaluationStatus;
use serde_json::json;

pub(super) fn open_metric_part(world: &mut ApplicationWorld) -> u64 {
    let doc = world.add_template(GuiTemplateKind::Part);
    world.pump(Vec::new());
    doc
}

pub(super) fn add_rect_extrude(
    world: &mut ApplicationWorld,
    work_plane_index: Option<i64>,
    p0: [f64; 2],
    p1: [f64; 2],
    distance: &str,
    operation: &str,
) {
    let client = Client::new(world.app().owner.document_host());
    let args = match work_plane_index {
        Some(idx) => CreateSketchArgs {
            work_plane_index: Some(Box::new(idx)),
            ..Default::default()
        },
        None => CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        },
    };
    let sk = client.sketch().create(&args).expect("create sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]),
            ..Default::default()
        })
        .expect("add rectangle");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": distance,
                "operation": operation,
            }))),
        })
        .expect("extrude rectangle");
    world.pump(Vec::new());
}

pub(super) fn add_symmetric_extrude(
    world: &mut ApplicationWorld,
    plane: &str,
    p0: [f64; 2],
    p1: [f64; 2],
    distance: &str,
) {
    let client = Client::new(world.app().owner.document_host());
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: plane.into(),
            ..Default::default()
        })
        .expect("create symmetric sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]),
            ..Default::default()
        })
        .expect("add rectangle");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": distance,
                "direction": "symmetric",
                "operation": "new",
            }))),
        })
        .expect("extrude symmetric block");
    world.pump(Vec::new());
}

pub(super) fn add_work_plane_frame(
    world: &mut ApplicationWorld,
    origin_mm: [f64; 3],
    x_axis: [f64; 3],
    y_axis: [f64; 3],
) -> i64 {
    let wp = Client::new(world.app().owner.document_host())
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(origin_mm.to_vec()),
            x_axis: Some(x_axis.to_vec()),
            y_axis: Some(y_axis.to_vec()),
            ..Default::default()
        })
        .expect("create fixed-frame work plane");
    assert!(wp.healthy, "expected healthy work plane");
    world.pump(Vec::new());
    wp.index
}

pub(super) fn add_face_draft(
    world: &mut ApplicationWorld,
    pull_point_mm: [f64; 3],
    pull_normal: [f64; 3],
    face_point_mm: [f64; 3],
    face_normal: [f64; 3],
    angle: &str,
) {
    Client::new(world.app().owner.document_host())
        .features()
        .add(&AddFeatureArgs {
            kind: "draft".into(),
            args: JsonValue(Some(json!({
                "mode": "fixed-plane",
                "pullDirectionGeom": { "point": pull_point_mm, "normal": pull_normal },
                "facesGeom": [{ "point": face_point_mm, "normal": face_normal }],
                "angle": angle,
                "automaticBlending": true,
            }))),
        })
        .expect("add face draft");
    world.pump(Vec::new());
}

pub(super) fn solid_volume(world: &mut ApplicationWorld) -> f64 {
    let doc = world.active_id();
    let app = world.app();
    let ws = app.owner.documents().workspace();
    let session = ws.session(doc).unwrap();
    let guid = ws.identity(doc).unwrap().internal_name;
    let eval = app.owner.part_scenes_current(doc).unwrap();
    eval.ordered_bodies()
        .next()
        .expect("expected active solid body")
        .volume(session.history(), guid)
        .expect("expected analytic solid volume")
}

pub(super) fn assert_all_features_healthy(world: &mut ApplicationWorld) {
    let doc = world.active_id();
    let app = world.app();
    let eval = app.owner.part_scenes_current(doc).unwrap();
    for record in eval.health() {
        assert_eq!(
            record.status,
            FeatureEvaluationStatus::Healthy,
            "expected every feature healthy, got {record:?}"
        );
    }
}

pub(super) fn face_centers(world: &mut ApplicationWorld) -> Vec<[f64; 3]> {
    let doc = world.active_id();
    let app = world.app();
    let ws = app.owner.documents().workspace();
    let session = ws.session(doc).unwrap();
    let guid = ws.identity(doc).unwrap().internal_name;
    let eval = app.owner.part_scenes_current(doc).unwrap();
    let body = eval.ordered_bodies().next().expect("expected solid body");
    body.face_reference_keys(session.history(), guid)
        .unwrap()
        .into_iter()
        .filter_map(|key| body.face_bounds_center(session.history(), guid, &key).ok())
        .collect()
}
