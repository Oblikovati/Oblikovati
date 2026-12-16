// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box port of `#4298` #11 (`native_gui_loop.rs:121`):
//! creates an unsaved metric part document in a live window, defines a model parameter,
//! sketches a closed rectangle on the XY plane, extrudes it, and verifies live document state.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    client::Client,
    wire::{
        AddConstraintArgs, AddSketchEntityArgs, BodyPhysicalPropertiesArgs, CreateDocumentArgs,
        CreateSketchArgs, ParameterSetArgs, featureargs,
    },
};
use oblikovati_bdd::{AppProcess, LaunchMode, WireCaller};

const RECT_WIDTH_MM: f64 = 20.0;
const RECT_HEIGHT_MM: f64 = 10.0;

#[test]
fn live_new_part_creates_unsaved_doc_parameter_sketch_and_extrude() {
    let proc = spawn_live_window();
    let client = proc.client();
    let doc_id = create_unsaved_part(&client);
    assert_active_unsaved_part(&client, doc_id);
    create_size_parameter(&client);
    let sketch_index = create_xy_sketch(&client);
    draw_closed_rectangle(&client, sketch_index);
    extrude_rectangle(&client, sketch_index);
    assert_extruded_volume(&client);
}

fn spawn_live_window() -> AppProcess {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::LiveWindowTcp,
        &[],
        &[
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
            ("WAYLAND_DISPLAY", ""),
            ("WINIT_UNIX_BACKEND", "x11"),
        ],
    )
    .expect("spawn live oblikovati window");
    #[cfg(target_os = "linux")]
    {
        let win = proc
            .wait_for_os_window(150)
            .expect("mapped live X11 window");
        assert!(win.bounds[2] >= 640 && win.bounds[3] >= 400);
    }
    proc
}

fn create_unsaved_part(client: &Client<&WireCaller>) -> u64 {
    let doc = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "NativePartWorkflow".into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
    assert!(doc.id > 0);
    doc.id
}

fn assert_active_unsaved_part(client: &Client<&WireCaller>, expected_id: u64) {
    let list = client.documents().list().expect("documents.list");
    let docs = list.documents.unwrap_or_default();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0].id, expected_id);
    assert!(docs[0].active);
    assert_eq!(docs[0].name, "NativePartWorkflow");
}

fn create_size_parameter(client: &Client<&WireCaller>) {
    client
        .parameters()
        .add(&ParameterSetArgs {
            name: "size".into(),
            expression: "20 mm".into(),
            ..Default::default()
        })
        .expect("parameters.add(size)");
}

fn create_xy_sketch(client: &Client<&WireCaller>) -> i64 {
    let sketch = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)");
    sketch.sketch_index
}

fn draw_closed_rectangle(client: &Client<&WireCaller>, sketch_index: i64) {
    let (w, h) = (RECT_WIDTH_MM, RECT_HEIGHT_MM);
    let segs = [
        ([0.0, 0.0], [w, 0.0]),
        ([w, 0.0], [w, h]),
        ([w, h], [0.0, h]),
        ([0.0, h], [0.0, 0.0]),
    ];
    let pts: Vec<[u64; 2]> = segs
        .into_iter()
        .map(|(p0, p1)| add_line(client, sketch_index, p0, p1))
        .collect();
    for idx in 0..pts.len() {
        let next = (idx + 1) % pts.len();
        add_coincident(client, sketch_index, pts[idx][1], pts[next][0]);
    }
}

fn add_line(
    client: &Client<&WireCaller>,
    sketch_index: i64,
    p0: [f64; 2],
    p1: [f64; 2],
) -> [u64; 2] {
    let reply = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index,
            kind: "line".into(),
            points: Some(vec![Some(vec![p0[0], p0[1]]), Some(vec![p1[0], p1[1]])]),
            ..Default::default()
        })
        .expect("sketch.addEntity(line)");
    let ids = reply.point_i_ds.as_deref().unwrap_or(&[]);
    [
        ids.first().copied().unwrap_or(0),
        ids.get(1).copied().unwrap_or(0),
    ]
}

fn add_coincident(client: &Client<&WireCaller>, sketch_index: i64, a: u64, b: u64) {
    if a == 0 || b == 0 || a == b {
        return;
    }
    client
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index,
            kind: "coincident".into(),
            entities: Some(vec![a, b]),
            ..Default::default()
        })
        .expect("constrain.add(coincident)");
}

fn extrude_rectangle(client: &Client<&WireCaller>, sketch_index: i64) {
    let extrude = featureargs::Extrude {
        sketch_index,
        distance: "15 mm".into(),
        operation: "new".into(),
        ..Default::default()
    };
    client
        .features()
        .add_feature(&extrude)
        .expect("features.add(extrude)");
}

fn assert_extruded_volume(client: &Client<&WireCaller>) {
    let props = client
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProperties");
    assert!(
        props.volume_mm3 > 2500.0 && props.volume_mm3 < 3500.0,
        "expected ~3000 mm^3, got {}",
        props.volume_mm3
    );
}
