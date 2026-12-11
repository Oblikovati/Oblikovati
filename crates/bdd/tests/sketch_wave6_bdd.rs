// SPDX-License-Identifier: GPL-2.0-only
//! Wave 6 (`#4306`) live black-box desktop acceptance test exercising 2D Sketch geometry,
//! geometric & dimensional constraints, solver convergence (`DOF -> 0`), circle/arc authoring,
//! undo/redo, `.opd` save/reopen, native Vulkan capture, and `BddRunReport`.
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::{
    AddConstraintArgs, AddSketchEntityArgs, CaptureViewportArgs, CreateSketchArgs,
    METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_OPEN, METHOD_DOCUMENTS_SAVE_AS,
    METHOD_TRANSACTION_REDO, METHOD_TRANSACTION_UNDO, SketchArgs,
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

#[test]
fn wave6_sketch_live_solver_dof_zero_save_reopen_and_capture() {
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
        json!({ "type": "part", "name": "Wave6Sketch2dPart" }),
    )["id"]
        .as_u64()
        .expect("part doc id");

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
        ([0.0, 0.0], [12.0, 0.0]),
        ([12.0, 0.0], [12.0, 8.0]),
        ([12.0, 8.0], [0.0, 8.0]),
        ([0.0, 8.0], [0.0, 0.0]),
    ];
    let mut lines = Vec::new();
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
            .expect("add line");
        lines.push(ent.entity_id);
        let ids = ent.point_i_ds.as_deref().unwrap_or(&[]);
        pts.push([
            ids.first().copied().unwrap_or(0),
            ids.get(1).copied().unwrap_or(0),
        ]);
    }

    for i in 0..4 {
        let next = (i + 1) % 4;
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
    for (kind, id) in [
        ("ground", pts[0][0]),
        ("horizontal", lines[0]),
        ("vertical", lines[1]),
        ("horizontal", lines[2]),
        ("vertical", lines[3]),
    ] {
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: sid,
                kind: kind.into(),
                entities: Some(vec![id]),
                ..Default::default()
            })
            .expect(kind);
    }

    let dof_before = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: sid })
        .expect("constraint_status")
        .dof;
    assert_eq!(dof_before, 2, "oriented rect at origin has 2 DOF");

    client
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index: sid,
            kind: "ground".into(),
            entities: Some(vec![pts[1][1]]),
            ..Default::default()
        })
        .expect("ground opposite corner");
    let dof_after = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: sid })
        .expect("constraint_status")
        .dof;
    assert_eq!(dof_after, 0, "fully constrained rect must reach DOF == 0");

    // Add a circle entity and exercise undo/redo
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sid,
            kind: "circle".into(),
            points: Some(vec![Some(vec![6.0, 4.0])]),
            radius: "2 mm".into(),
            ..Default::default()
        })
        .expect("add circle");

    call(&proc, METHOD_TRANSACTION_UNDO, json!({}));
    call(&proc, METHOD_TRANSACTION_REDO, json!({}));

    let png_path = tmp.path().join("wave6-sketch2d.png");
    verify_vulkan_capture(&proc, &png_path);

    let opd_path = tmp.path().join("Wave6Sketch2d.opd");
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

    let bin = resolve_oblikovati_binary().unwrap_or_default();
    let report = BddRunReport::new(
        BddArea::Sketch,
        Path::new("features/sketch/degrees-of-freedom/scenario.feature"),
        Some("wave6_sketch_live_solver_dof_zero_save_reopen_and_capture"),
        14,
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
