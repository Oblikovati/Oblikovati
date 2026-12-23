// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire helpers and sub-suites for Wave-5 Solid-Model regressions.

pub(crate) mod long_feature_history;
pub(crate) mod sketch_edit_latency;
pub(crate) mod tangent_arc_loop;
pub(crate) mod two_arc_two_line_profile;

use oblikovati_api::{
    client::Client,
    json::{EmptyObject, JsonValue},
    wire::{
        AddConstraintArgs, AddFeatureArgs, AddSketchEntityArgs, BodyInfo,
        BodyPhysicalPropertiesArgs, CreateDocumentArgs, CreateSketchArgs, ModelHealthArgs,
    },
};
use oblikovati_bdd::{AppProcess, LaunchMode, WireCaller, mm_point};

pub(crate) fn spawn_live_desktop() -> AppProcess {
    let env = [
        ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
        ("WAYLAND_DISPLAY", ""),
        ("WINIT_UNIX_BACKEND", "x11"),
    ];
    let proc = AppProcess::spawn_with_env(LaunchMode::LiveWindowTcp, &[], &env)
        .expect("spawn live oblikovati desktop window");
    verify_mapped_os_window(&proc);
    proc
}

#[cfg(target_os = "linux")]
fn verify_mapped_os_window(proc: &AppProcess) {
    let win = proc
        .wait_for_os_window(150)
        .expect("mapped live X11 window");
    assert!(win.bounds[2] >= 640 && win.bounds[3] >= 400);
}

#[cfg(not(target_os = "linux"))]
fn verify_mapped_os_window(proc: &AppProcess) {
    assert!(proc.pid() > 0);
}

pub(crate) fn create_part_doc(client: &Client<&WireCaller>, name: &str) {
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

pub(crate) fn create_xy_sketch(client: &Client<&WireCaller>) -> i64 {
    client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("sketch.create(XY)")
        .sketch_index
}

/// The contract gives the origin of a fixed frame in centimeters (#4436).
pub(crate) fn frame_origin_mm(origin: [f64; 3]) -> Option<Vec<f64>> {
    Some(origin.map(|value| value / 10.0).to_vec())
}

pub(crate) fn add_line_mm(
    client: &Client<&WireCaller>,
    sketch_index: i64,
    start: [f64; 2],
    end: [f64; 2],
) -> (u64, [u64; 2]) {
    let args = AddSketchEntityArgs {
        sketch_index,
        kind: "line".into(),
        points: Some(vec![mm_point(start), mm_point(end)]),
        ..Default::default()
    };
    let res = client.sketch().add_entity(&args).expect("addEntity(line)");
    let ids = res.point_i_ds.expect("line point IDs");
    (res.entity_id, [ids[0], ids[1]])
}

pub(crate) fn add_arc_mm(
    client: &Client<&WireCaller>,
    sketch_index: i64,
    pts: [[f64; 2]; 3],
    ccw: bool,
) -> (u64, [u64; 3]) {
    let wire_pts = pts.iter().map(|p| mm_point(*p)).collect();
    let res = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index,
            kind: "arc".into(),
            variant: "centerStartEnd".into(),
            points: Some(wire_pts),
            ccw,
            ..Default::default()
        })
        .expect("sketch.addEntity(arc)");
    let ids = res.point_i_ds.expect("arc point IDs");
    (res.entity_id, [ids[0], ids[1], ids[2]])
}

pub(crate) fn add_circle_mm(
    client: &Client<&WireCaller>,
    sketch_index: i64,
    center: [f64; 2],
    radius_expr: &str,
) -> u64 {
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index,
            kind: "circle".into(),
            points: Some(vec![mm_point(center)]),
            radius: radius_expr.into(),
            ..Default::default()
        })
        .expect("sketch.addEntity(circle)")
        .entity_id
}

pub(crate) fn add_constraint(
    client: &Client<&WireCaller>,
    sketch_index: i64,
    kind: &str,
    entities: &[u64],
) {
    client
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index,
            kind: kind.into(),
            entities: Some(entities.to_vec()),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("constrain.add({kind}) failed: {e}"));
}

pub(crate) fn add_feature(
    client: &Client<&WireCaller>,
    kind: &str,
    params: serde_json::Value,
) -> i64 {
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

pub(crate) fn list_bodies(client: &Client<&WireCaller>) -> Vec<BodyInfo> {
    client
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default()
}

pub(crate) fn body_volume_mm3(client: &Client<&WireCaller>) -> f64 {
    client
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProperties")
        .volume_mm3
}

pub(crate) fn assert_model_healthy(client: &Client<&WireCaller>) {
    let health = client
        .analysis()
        .model_health(&ModelHealthArgs::default())
        .expect("analysis.modelHealth");
    assert_eq!(health.overall, "ok", "expected ok model health: {health:?}");
    assert_eq!(health.sick_count, 0, "expected 0 sick features: {health:?}");
}
