// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation tests for #4362 (Combine via add_feature) and #4361 (Thin Extrude & Revolve).
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs},
};
use oblikovati_automation::{
    FileHost, PartReplayService, PartUpdateAccess, feature_args_schema::feature_kind_infos,
};
use serde_json::json;
use std::f64::consts::PI;

use crate::draft_harness as harness;
use harness::{TestExtrudeAccess, TestFiles, TestGuids, part_workspace_mm};

pub(crate) fn add_rect_body_mm(
    files: &mut TestFiles,
    guids: &mut TestGuids,
    replay: &mut PartReplayService,
    extrude: &TestExtrudeAccess,
    bounds: [f64; 4],
    height_mm: f64,
) {
    let [x0, y0, x1, y1] = bounds;
    let client = Client::new(
        FileHost::new(files, guids, "test")
            .with_extrusion(extrude)
            .with_part_update(replay),
    );
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("create sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(vec![x0, y0]), Some(vec![x1, y1])]),
            ..Default::default()
        })
        .expect("add rect");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": format!("{height_mm} mm"),
                "operation": "new"
            }))),
        })
        .expect("extrude box");
}

pub(crate) fn body_volumes_mm3(files: &mut TestFiles, replay: &mut PartReplayService) -> Vec<f64> {
    let doc = files.workspace().active_document().expect("active doc");
    replay.ensure_part(files, doc).expect("ensure part");
    let eval = replay.current_part(files, doc).expect("eval part");
    let guid = files.workspace().identity(doc).unwrap().internal_name;
    let history = files.workspace().session(doc).unwrap().history();
    eval.ordered_bodies()
        .map(|b| b.volume(history, guid).unwrap() * 1000.0)
        .collect()
}

pub(crate) fn assert_close(actual: f64, expected: f64, label: &str) {
    let rel = (actual - expected).abs() / expected.abs().max(1.0);
    assert!(
        rel < 1e-4,
        "{label}: actual={actual:.4} mm³, expected={expected:.4} mm³ (rel={rel:.6})"
    );
}

#[test]
fn list_feature_kinds_lists_combine_and_unknown_kind_lists_supported() {
    let kinds = feature_kind_infos();
    assert!(
        kinds.iter().any(|k| k.kind == "combine"),
        "list_feature_kinds must include combine"
    );
    let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
    let client = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    );
    let err = client
        .features()
        .add(&AddFeatureArgs {
            kind: "totally_unknown_kind".into(),
            args: JsonValue(Some(json!({}))),
        })
        .expect_err("unknown kind must fail");
    let msg = err.to_string();
    assert!(
        msg.contains("combine") && msg.contains("extrude") && !msg.contains("expected extrude"),
        "expected unknown-kind error to list valid feature kinds, got: {msg}"
    );
}

#[test]
fn combine_join_cut_intersect_keep_tools_and_multi_tool() {
    for (op, expected_mm3) in [("join", 1750.0), ("cut", 750.0), ("intersect", 250.0)] {
        let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
        // Two 10x10x10 mm cubes overlapping on [5..10]x[0..5]x[0..10] -> overlap = 250 mm³
        add_rect_body_mm(
            &mut files,
            &mut guids,
            &mut replay,
            &extrude,
            [0.0, 0.0, 10.0, 10.0],
            10.0,
        );
        add_rect_body_mm(
            &mut files,
            &mut guids,
            &mut replay,
            &extrude,
            [5.0, 0.0, 15.0, 5.0],
            10.0,
        );
        // Second box is 10x5x10 = 500 mm³, overlap = 5x5x10 = 250 mm³.
        let expected = match op {
            "join" => 1000.0 + 500.0 - 250.0,
            "cut" => 1000.0 - 250.0,
            _ => expected_mm3,
        };
        let client = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        );
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "combine".into(),
                args: JsonValue(Some(json!({
                    "targetIndex": 0,
                    "toolIndex": 1,
                    "operation": op
                }))),
            })
            .expect("combine");
        let vols = body_volumes_mm3(&mut files, &mut replay);
        assert_eq!(vols.len(), 1, "combine {op}: expected 1 body");
        assert_close(vols[0], expected, op);
    }

    // keepToolBodies: true + baseBody/toolBodies by name
    let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_rect_body_mm(
        &mut files,
        &mut guids,
        &mut replay,
        &extrude,
        [0.0, 0.0, 10.0, 10.0],
        10.0,
    );
    add_rect_body_mm(
        &mut files,
        &mut guids,
        &mut replay,
        &extrude,
        [5.0, 0.0, 15.0, 5.0],
        10.0,
    );
    {
        let client = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        );
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "combine".into(),
                args: JsonValue(Some(json!({
                    "baseBody": "Solid1",
                    "toolBodies": ["Solid2"],
                    "operation": "cut",
                    "keepToolBodies": true
                }))),
            })
            .expect("combine keepToolBodies");
    }
    let mut vols = body_volumes_mm3(&mut files, &mut replay);
    assert_eq!(vols.len(), 2, "keepToolBodies must retain tool body");
    vols.sort_by(f64::total_cmp);
    assert_close(vols[0], 500.0, "kept tool body");
    assert_close(vols[1], 750.0, "cut base with keepToolBodies");

    // Multi-tool toolIndices: [1, 2]
    let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_rect_body_mm(
        &mut files,
        &mut guids,
        &mut replay,
        &extrude,
        [0.0, 0.0, 20.0, 10.0],
        10.0,
    );
    add_rect_body_mm(
        &mut files,
        &mut guids,
        &mut replay,
        &extrude,
        [0.0, 0.0, 4.0, 5.0],
        10.0,
    );
    add_rect_body_mm(
        &mut files,
        &mut guids,
        &mut replay,
        &extrude,
        [16.0, 0.0, 20.0, 5.0],
        10.0,
    );
    {
        let client = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        );
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "combine".into(),
                args: JsonValue(Some(json!({
                    "targetIndex": 0,
                    "toolIndices": [1, 2],
                    "operation": "cut"
                }))),
            })
            .expect("multi-tool combine");
    }
    let vols = body_volumes_mm3(&mut files, &mut replay);
    assert_eq!(vols.len(), 1);
    assert_close(vols[0], 2000.0 - 200.0 - 200.0, "multi-tool cut");
}

#[test]
fn thin_extrude_open_polyline_and_closed_profiles_via_add_feature() {
    // Open L-profile: one-side, mid-plane, two-sides
    for (dir, t1, t2, expected) in [
        ("one-side", "4 mm", None, 5280.0),
        ("mid-plane", "4 mm", None, 5600.0),
        ("two-sides", "4 mm", Some("2 mm"), 8160.0),
    ] {
        let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
        {
            let client = Client::new(
                FileHost::new(&mut files, &mut guids, "test")
                    .with_extrusion(&extrude)
                    .with_part_update(&mut replay),
            );
            let sk = client
                .sketch()
                .create(&CreateSketchArgs {
                    plane: "xy".into(),
                    ..Default::default()
                })
                .expect("sketch");
            for (a, b) in [([0.0, 0.0], [40.0, 0.0]), ([40.0, 0.0], [40.0, 30.0])] {
                client
                    .sketch()
                    .add_entity(&AddSketchEntityArgs {
                        sketch_index: sk.sketch_index,
                        kind: "line".into(),
                        points: Some(vec![Some(vec![a[0], a[1]]), Some(vec![b[0], b[1]])]),
                        ..Default::default()
                    })
                    .expect("line");
            }
            let mut args = json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": "20 mm",
                "operation": "new",
                "thinThickness": t1,
                "thinDirection": dir
            });
            if let Some(val) = t2 {
                args["thinThickness2"] = json!(val);
            }
            client
                .features()
                .add(&AddFeatureArgs {
                    kind: "extrude".into(),
                    args: JsonValue(Some(args)),
                })
                .expect("thin extrude open");
        }
        let vols = body_volumes_mm3(&mut files, &mut replay);
        assert_eq!(vols.len(), 1);
        assert_close(vols[0], expected, dir);
    }

    // Closed rectangle thin cut from 50x40x10 block
    let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_rect_body_mm(
        &mut files,
        &mut guids,
        &mut replay,
        &extrude,
        [-10.0, -10.0, 40.0, 30.0],
        10.0,
    );
    {
        let client = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        );
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "xy".into(),
                ..Default::default()
            })
            .expect("sketch");
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "rectangle".into(),
                points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![30.0, 20.0])]),
                ..Default::default()
            })
            .expect("rect");
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": sk.sketch_index,
                    "profileIndex": 0,
                    "distance": "5 mm",
                    "operation": "cut",
                    "thinThickness": "2 mm",
                    "thinDirection": "mid-plane"
                }))),
            })
            .expect("thin extrude cut");
    }
    let vols = body_volumes_mm3(&mut files, &mut replay);
    assert_eq!(vols.len(), 1);
    assert_close(vols[0], 19000.0, "thin extrude cut rect");

    // Closed circle thin boss (mid-plane)
    let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
    {
        let client = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        );
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "xy".into(),
                ..Default::default()
            })
            .expect("sketch");
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "circle".into(),
                points: Some(vec![Some(vec![0.0, 0.0])]),
                radius: "10 mm".into(),
                ..Default::default()
            })
            .expect("circle");
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": sk.sketch_index,
                    "profileIndex": 0,
                    "distance": "20 mm",
                    "operation": "new",
                    "thinThickness": "2 mm",
                    "thinDirection": "mid-plane"
                }))),
            })
            .expect("thin extrude circle");
    }
    let vols = body_volumes_mm3(&mut files, &mut replay);
    assert_eq!(vols.len(), 1);
    assert_close(vols[0], 800.0 * PI, "thin extrude circle");
}

#[test]
fn thin_feature_rejects_numeric_thin_thickness() {
    let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
    let client = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    );
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(vec![5.0, 0.0]), Some(vec![10.0, 10.0])]),
            ..Default::default()
        })
        .expect("rect");
    let err = client
        .features()
        .add(&AddFeatureArgs {
            kind: "revolve".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "axisRef": "origin/axis/y",
                "angle": "360 deg",
                "operation": "new",
                "thinThickness": 2.0
            }))),
        })
        .expect_err("numeric thinThickness must fail");
    let msg = err.to_string();
    assert!(
        msg.contains("thinThickness") && msg.contains("2.0"),
        "expected error naming thinThickness and 2.0, got: {msg}"
    );
}
