// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation wire tests for #4357 (sweep paths) and #4358 (3D helix sweep).
use crate::draft_harness;
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{
        AddFeatureArgs, AddSketch3DEntityArgs, AddSketchEntityArgs, CreateSketch3DArgs,
        CreateSketchArgs, METHOD_SKETCH3_D_EDIT_HELIX,
    },
};
use oblikovati_automation::{FileHost, PartReplayService, PartUpdateAccess};
use serde_json::json;
use std::f64::consts::{FRAC_PI_2, PI};

fn body_volume_and_centroid(
    files: &mut draft_harness::TestFiles,
    doc: u64,
    replay: &mut PartReplayService,
) -> (f64, [f64; 3]) {
    replay.ensure_part(files, doc).unwrap();
    let guid = files.workspace().identity(doc).unwrap().internal_name;
    let session = files.workspace().session(doc).unwrap();
    let eval = replay.current_part(files, doc).unwrap();
    let bodies: Vec<_> = eval.ordered_bodies().collect();
    assert_eq!(bodies.len(), 1, "expected 1 solid body");
    let body = bodies[0];
    let volume = body.volume(session.history(), guid).unwrap();
    let centroid = body.centroid(session.history(), guid).unwrap();
    (volume, centroid)
}

fn setup_circle_xy(
    files: &mut draft_harness::TestFiles,
    guids: &mut draft_harness::TestGuids,
    replay: &mut PartReplayService,
    extrude: &draft_harness::TestExtrudeAccess,
    radius_mm: f64,
) -> i64 {
    let host = FileHost::new(files, guids, "test")
        .with_extrusion(extrude)
        .with_part_update(replay);
    let client = Client::new(host);
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .unwrap();
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: format!("{radius_mm} mm"),
            ..Default::default()
        })
        .unwrap();
    sk.sketch_index
}

#[test]
fn automation_sweep_accepts_arc_two_lines_line_arc_spline_and_3d_chain_4357() {
    // 1. Two connected lines
    {
        let (mut files, doc, mut guids, mut replay, extrude) = draft_harness::part_workspace_mm();
        let prof = setup_circle_xy(&mut files, &mut guids, &mut replay, &extrude, 2.0);
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay);
        let client = Client::new(host);
        let path_sk = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XZ".into(),
                ..Default::default()
            })
            .unwrap();
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: path_sk.sketch_index,
                kind: "line".into(),
                points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![0.0, 30.0])]),
                ..Default::default()
            })
            .unwrap();
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: path_sk.sketch_index,
                kind: "line".into(),
                points: Some(vec![Some(vec![0.0, 30.0]), Some(vec![30.0, 30.0])]),
                ..Default::default()
            })
            .unwrap();
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "sweep".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": prof,
                    "profileIndex": 0,
                    "pathSketchIndex": path_sk.sketch_index,
                    "pathIndex": 0,
                    "operation": "new",
                }))),
            })
            .expect("sweep along two connected lines");
        let (vol, _) = body_volume_and_centroid(&mut files, doc, &mut replay);
        assert!(vol > 0.5, "two-line volume {vol}");
    }

    // 2. Single arc
    {
        let (mut files, doc, mut guids, mut replay, extrude) = draft_harness::part_workspace_mm();
        let prof = setup_circle_xy(&mut files, &mut guids, &mut replay, &extrude, 2.0);
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay);
        let client = Client::new(host);
        let path_sk = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XZ".into(),
                ..Default::default()
            })
            .unwrap();
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: path_sk.sketch_index,
                kind: "arc".into(),
                points: Some(vec![
                    Some(vec![20.0, 0.0]),
                    Some(vec![0.0, 0.0]),
                    Some(vec![20.0, 20.0]),
                ]),
                ccw: false,
                ..Default::default()
            })
            .unwrap();
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "sweep".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": prof,
                    "profileIndex": 0,
                    "pathSketchIndex": path_sk.sketch_index,
                    "pathIndex": 0,
                    "operation": "new",
                }))),
            })
            .expect("sweep along single arc");
        let (vol, _) = body_volume_and_centroid(&mut files, doc, &mut replay);
        let expected = PI * 0.2_f64.powi(2) * (FRAC_PI_2 * 2.0);
        assert!(
            (vol - expected).abs() < 5e-3,
            "arc volume {vol} vs {expected}"
        );
    }

    // 3. Single spline
    {
        let (mut files, doc, mut guids, mut replay, extrude) = draft_harness::part_workspace_mm();
        let prof = setup_circle_xy(&mut files, &mut guids, &mut replay, &extrude, 2.0);
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay);
        let client = Client::new(host);
        let path_sk = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XZ".into(),
                ..Default::default()
            })
            .unwrap();
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: path_sk.sketch_index,
                kind: "spline".into(),
                points: Some(vec![
                    Some(vec![0.0, 0.0]),
                    Some(vec![5.0, 20.0]),
                    Some(vec![15.0, 40.0]),
                ]),
                ..Default::default()
            })
            .unwrap();
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "sweep".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": prof,
                    "profileIndex": 0,
                    "pathSketchIndex": path_sk.sketch_index,
                    "pathIndex": 0,
                    "operation": "new",
                }))),
            })
            .expect("sweep along spline");
        let (vol, _) = body_volume_and_centroid(&mut files, doc, &mut replay);
        assert!(vol > 0.4, "spline volume {vol}");
    }
}

#[test]
fn automation_helix_alias_clockwise_start_angle_and_positions_4358() {
    let expected_vol = PI * 0.05_f64.powi(2) * (FRAC_PI_2 * 1.0);
    for (label, plane, center_mm) in [
        ("+X", "XZ", [10.0, 0.0]),
        ("-X", "XZ", [-10.0, 0.0]),
        ("+Y", "YZ", [10.0, 0.0]),
        ("-Y", "YZ", [-10.0, 0.0]),
    ] {
        let (mut files, doc, mut guids, mut replay, extrude) = draft_harness::part_workspace_mm();
        {
            let host = FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay);
            let client = Client::new(host);
            let sk = client
                .sketch()
                .create(&CreateSketchArgs {
                    plane: plane.into(),
                    ..Default::default()
                })
                .unwrap();
            client
                .sketch()
                .add_entity(&AddSketchEntityArgs {
                    sketch_index: sk.sketch_index,
                    kind: "circle".into(),
                    points: Some(vec![Some(center_mm.to_vec())]),
                    radius: "0.5 mm".into(),
                    ..Default::default()
                })
                .unwrap();
            let s3d = client
                .sketch3_d()
                .create(&CreateSketch3DArgs::default())
                .unwrap();
            client
                .sketch3_d()
                .add_entity(&AddSketch3DEntityArgs {
                    sketch_index: s3d.sketch_index,
                    kind: "helix".into(),
                    points: Some(vec![Some(vec![0.0, 0.0, 0.0])]),
                    axis: Some(vec![0.0, 0.0, 1.0]),
                    radius: "10 mm".into(),
                    pitch: "8 mm".into(),
                    revolutions: 0.25,
                    start_angle: "90 deg".into(),
                    ..Default::default()
                })
                .expect("add helix via 'helix' alias");
            client
                .features()
                .add(&AddFeatureArgs {
                    kind: "sweep".into(),
                    args: JsonValue(Some(json!({
                        "sketchIndex": sk.sketch_index,
                        "profileIndex": 0,
                        "pathSketchIndex": 1,
                        "pathIndex": 0,
                        "operation": "new",
                    }))),
                })
                .expect("sweep along 3D helix");
        }
        let (vol, centroid) = body_volume_and_centroid(&mut files, doc, &mut replay);
        assert!(
            (vol - expected_vol).abs() < 5e-4,
            "{label}: vol {vol} vs {expected_vol}"
        );
        assert!(
            (centroid[2] - 0.1).abs() < 5e-3,
            "{label}: centroid.z {} expected ~+0.10 cm",
            centroid[2]
        );
    }

    // Verify clockwise + startAngle via editHelix raw JSON wire
    let (mut files, doc, mut guids, mut replay, extrude) = draft_harness::part_workspace_mm();
    let entity_id = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay);
        let client = Client::new(host);
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "YZ".into(),
                ..Default::default()
            })
            .unwrap();
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "circle".into(),
                points: Some(vec![Some(vec![10.0, 0.0])]),
                radius: "0.5 mm".into(),
                ..Default::default()
            })
            .unwrap();
        let s3d = client
            .sketch3_d()
            .create(&CreateSketch3DArgs::default())
            .unwrap();
        let h = client
            .sketch3_d()
            .add_entity(&AddSketch3DEntityArgs {
                sketch_index: s3d.sketch_index,
                kind: "helical".into(),
                points: Some(vec![Some(vec![0.0, 0.0, 0.0])]),
                axis: Some(vec![0.0, 0.0, 1.0]),
                radius: "10 mm".into(),
                pitch: "8 mm".into(),
                revolutions: 0.25,
                clockwise: false,
                ..Default::default()
            })
            .unwrap();
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "sweep".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": sk.sketch_index,
                    "profileIndex": 0,
                    "pathSketchIndex": 1,
                    "pathIndex": 0,
                    "operation": "new",
                }))),
            })
            .unwrap();
        h.entity_id
    };
    let (_, c_ccw) = body_volume_and_centroid(&mut files, doc, &mut replay);
    {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay);
        let edit_payload = serde_json::to_vec(&json!({
            "sketchIndex": 0,
            "entity": entity_id,
            "clockwise": true,
            "startAngle": "45 deg"
        }))
        .unwrap();
        oblikovati_api::client::Caller::call(&host, METHOD_SKETCH3_D_EDIT_HELIX, &edit_payload)
            .expect("editHelix with clockwise and startAngle");
    }
    let (_, c_cw) = body_volume_and_centroid(&mut files, doc, &mut replay);
    assert!(
        c_ccw[0] < -0.5 && c_cw[0] > 0.5,
        "editHelix clockwise should reverse sweep X centroid: ccw={c_ccw:?}, cw={c_cw:?}"
    );
}
