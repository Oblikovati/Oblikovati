// SPDX-License-Identifier: GPL-2.0-only
//! Wave 5 (`#4305`) live black-box desktop acceptance test exercising the full Solid-Model
//! workflow through the real native `oblikovati` window over public `oblikovati-api` wire
//! calls (`sketch.*`, `features.add`, `body.*`, `workPlanes.create`, `transaction.{undo,redo}`,
//! `.opd` save/reopen, Vulkan capture, and `BddRunReport`).
#![allow(unused_crate_dependencies)]

use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    types::WORK_PLANE_OFFSET,
    wire::{
        AddConstraintArgs, AddFeatureArgs, AddSketchEntityArgs, BodyFaceGeometryArgs,
        BodyPhysicalPropertiesArgs, CaptureViewportArgs, CreateSketchArgs, METHOD_DOCUMENTS_CREATE,
        METHOD_DOCUMENTS_OPEN, METHOD_DOCUMENTS_SAVE_AS, METHOD_PARAMETERS_ADD,
        METHOD_PARAMETERS_SET, METHOD_TRANSACTION_REDO, METHOD_TRANSACTION_UNDO,
        METHOD_WORK_PLANES_CREATE,
    },
};
use oblikovati_bdd::{
    AppProcess, BddArea, BddRunReport, LaunchMode, resolve_oblikovati_binary, write_bdd_run_report,
};
use serde_json::{Value, json};
use std::path::Path;
use tempfile::TempDir;

fn call(proc: &AppProcess, method: &str, body: Value) -> Value {
    let raw = serde_json::to_vec(&body).expect("encode wire args");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|e| panic!("live wire call {method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode wire json")
}

fn verify_vulkan_capture(proc: &AppProcess, png_path: &Path) {
    proc.client()
        .view()
        .capture(&CaptureViewportArgs {
            path: png_path.to_string_lossy().into_owned(),
        })
        .expect("live Vulkan viewport.capture");
    let file = std::fs::File::open(png_path).expect("open captured PNG");
    let mut reader = png::Decoder::new(file).read_info().expect("decode PNG");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("PNG frame");
    assert!(info.width >= 64 && info.height >= 64);
}

fn add_xz_circle_sketch(proc: &AppProcess) -> i64 {
    let client = proc.client();
    let sid = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xz".into(),
            ..Default::default()
        })
        .expect("xz sketch.create")
        .sketch_index;
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: "10 mm".into(),
            ..Default::default()
        })
        .expect("xz circle");
    sid
}

fn verify_xz_default_extrude_grows_positive_y(proc: &AppProcess, png_path: &Path) {
    call(
        proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "XzPositiveY" }),
    );
    let sid = add_xz_circle_sketch(proc);
    let args: JsonValue = serde_json::from_value(
        json!({ "sketchIndex": sid, "profileIndex": 0, "distance": "20 mm", "operation": "new" }),
    )
    .expect("xz extrude args");
    let client = proc.client();
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args,
        })
        .expect("xz extrude");
    let props = client
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("xz body.physicalProps");
    assert!(
        (props.centroid_y_mm - 10.0).abs() < 0.1,
        "expected +10 mm Y centroid, got {}",
        props.centroid_y_mm
    );
    verify_vulkan_capture(proc, png_path);
}

#[test]
fn wave5_solid_model_live_workflow_save_reopen_and_capture() {
    let tmp = TempDir::new().expect("tempdir");
    let mut proc = AppProcess::spawn(LaunchMode::from_env(), &[]).expect("spawn live oblikovati");
    #[cfg(target_os = "linux")]
    if LaunchMode::from_env() == LaunchMode::LiveWindowTcp {
        let win = proc.wait_for_os_window(150).expect("live OS window");
        assert!(!win.title.is_empty());
    }

    let doc_id = call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "Wave5SolidModelPart" }),
    )["id"]
        .as_u64()
        .expect("part doc id");

    call(
        &proc,
        METHOD_PARAMETERS_ADD,
        json!({ "name": "block_height", "expression": "20 mm" }),
    );
    call(
        &proc,
        METHOD_PARAMETERS_SET,
        json!({ "name": "block_height", "expression": "25 mm" }),
    );

    let client = proc.client();
    let sid = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create")
        .sketch_index;

    let segs = [
        ([0.0, 0.0], [20.0, 0.0]),
        ([20.0, 0.0], [20.0, 15.0]),
        ([20.0, 15.0], [0.0, 15.0]),
        ([0.0, 15.0], [0.0, 0.0]),
    ];
    let mut pts = Vec::new();
    for (p0, p1) in segs {
        let ent = client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sid,
                kind: "line".into(),
                points: Some(vec![Some(vec![p0[0], p0[1]]), Some(vec![p1[0], p1[1]])]),
                ..Default::default()
            })
            .expect("sketch.addEntity");
        let ids = ent.point_i_ds.as_deref().unwrap_or(&[]);
        pts.push([
            ids.first().copied().unwrap_or(0),
            ids.get(1).copied().unwrap_or(0),
        ]);
    }
    for i in 0..pts.len() {
        let next = (i + 1) % pts.len();
        if pts[i][1] != 0 && pts[next][0] != 0 && pts[i][1] != pts[next][0] {
            client
                .constrain()
                .add(&AddConstraintArgs {
                    sketch_index: sid,
                    kind: "coincident".into(),
                    entities: Some(vec![pts[i][1], pts[next][0]]),
                    ..Default::default()
                })
                .expect("coincident");
        }
    }

    let args = JsonValue::parse(&json!({ "sketchIndex": sid, "distance": "10 mm" }).to_string())
        .expect("extrude args");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args,
        })
        .expect("features.add(extrude)");

    let bodies = client
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    let solid = bodies
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .expect("Solid1");
    assert_eq!(
        (solid.faces, solid.edges, solid.vertices, solid.shells),
        (6, 12, 8, 1)
    );

    let props = client
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProps");
    assert!(
        (props.volume_mm3 - 3000.0).abs() < 1.0,
        "expected 3000 mm^3, got {}",
        props.volume_mm3
    );

    let rkeys = client
        .model()
        .reference_keys()
        .expect("model.referenceKeys");
    let face_key = rkeys
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .and_then(|b| b.faces)
        .unwrap_or_default()
        .into_iter()
        .next()
        .expect("face key")
        .key;
    let face_geom = client
        .body()
        .face_geometry(&BodyFaceGeometryArgs {
            body_index: 0,
            face_key,
            ..Default::default()
        })
        .expect("body.faceGeometry");
    assert_eq!(face_geom.surface.kind, "plane");

    let wp = call(
        &proc,
        METHOD_WORK_PLANES_CREATE,
        json!({ "kind": WORK_PLANE_OFFSET.0, "refs": ["origin/plane/xy"], "offset": "15 mm" }),
    );
    assert_eq!(wp["healthy"], true);

    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    call(&proc, METHOD_TRANSACTION_REDO, json!({}));

    let png_path = tmp.path().join("wave5-solid-model.png");
    verify_vulkan_capture(&proc, &png_path);

    let opd_path = tmp.path().join("Wave5SolidModel.opd");
    call(
        &proc,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "document": doc_id, "newFullDocumentName": opd_path.to_str().unwrap() }),
    );
    let reopened = call(
        &proc,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": opd_path.to_str().unwrap() }),
    );
    assert!(reopened["id"].as_u64().is_some());
    verify_xz_default_extrude_grows_positive_y(&proc, &tmp.path().join("xz-positive-y.png"));

    let bin = resolve_oblikovati_binary().unwrap_or_default();
    let report = BddRunReport::new(
        BddArea::SolidModel,
        Path::new("features/solid-model/projection-fixtures/projection-fixtures.feature"),
        Some("wave5_solid_model_live_workflow_save_reopen_and_capture"),
        12,
        0,
        0,
        0,
        &bin,
        Vec::new(),
    );
    let written = write_bdd_run_report(tmp.path(), &report).expect("write report");
    assert!(written.is_file());
    proc.shutdown();
}
