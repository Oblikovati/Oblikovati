// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation tests for #4361 thin-feature Revolve and Sweep.
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs},
};
use oblikovati_automation::FileHost;
use serde_json::json;
use std::f64::consts::PI;

use crate::combine_and_thin_feature::{add_rect_body_mm, assert_close, body_volumes_mm3};
use crate::draft_harness::part_workspace_mm;

#[test]
fn thin_revolve_open_l_boss_and_closed_cut_and_invalid_thickness() {
    // Open L-profile thin revolve boss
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
        for (a, b) in [([10.0, 0.0], [20.0, 0.0]), ([20.0, 0.0], [20.0, 15.0])] {
            client
                .sketch()
                .add_entity(&AddSketchEntityArgs {
                    sketch_index: sk.sketch_index,
                    kind: "line".into(),
                    points: Some(vec![Some(vec![a[0], a[1]]), Some(vec![b[0], b[1]])]),
                    ..Default::default()
                })
                .expect("profile line");
        }
        let axis = client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "line".into(),
                points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![0.0, 50.0])]),
                construction: true,
                ..Default::default()
            })
            .expect("axis line");
        // Verify zero/negative thickness is refused cleanly
        let err = client
            .features()
            .add(&AddFeatureArgs {
                kind: "revolve".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": sk.sketch_index,
                    "profileIndex": 0,
                    "axisRef": format!("entity/{}", axis.entity_id),
                    "angle": "360 deg",
                    "operation": "new",
                    "thinThickness": "-2 mm"
                }))),
            })
            .expect_err("negative thinThickness must fail");
        assert!(
            err.to_string().contains("thinThickness") && err.to_string().contains("-2 mm"),
            "expected offending value in error, got: {err}"
        );
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "revolve".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": sk.sketch_index,
                    "profileIndex": 0,
                    "axisRef": format!("entity/{}", axis.entity_id),
                    "angle": "360 deg",
                    "operation": "new",
                    "thinThickness": "2 mm",
                    "thinDirection": "mid-plane"
                }))),
            })
            .expect("thin revolve open L");
    }
    let vols = body_volumes_mm3(&mut files, &mut replay);
    assert_eq!(vols.len(), 1);
    assert_close(vols[0], 1802.0 * PI, "thin revolve open L");

    // Closed rectangle thin revolve cut from revolved solid cylinder
    let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
    {
        let client = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        );
        // Base cylinder: R=30mm, y in [-5, 15] -> V = 18000*pi mm³
        let sk1 = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "xy".into(),
                ..Default::default()
            })
            .expect("sketch 1");
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk1.sketch_index,
                kind: "rectangle".into(),
                points: Some(vec![Some(vec![0.0, -5.0]), Some(vec![30.0, 15.0])]),
                ..Default::default()
            })
            .expect("base rect");
        let ax1 = client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk1.sketch_index,
                kind: "line".into(),
                points: Some(vec![Some(vec![0.0, -10.0]), Some(vec![0.0, 20.0])]),
                construction: true,
                ..Default::default()
            })
            .expect("axis 1");
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "revolve".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": sk1.sketch_index,
                    "profileIndex": 0,
                    "axisRef": format!("entity/{}", ax1.entity_id),
                    "angle": "360 deg",
                    "operation": "new"
                }))),
            })
            .expect("base cylinder revolve");

        // Thin revolve cut: rect r in [10,20], y in [0,10], mid-plane t=2mm -> removes 2400*pi mm³
        let sk2 = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "xy".into(),
                ..Default::default()
            })
            .expect("sketch 2");
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk2.sketch_index,
                kind: "rectangle".into(),
                points: Some(vec![Some(vec![10.0, 0.0]), Some(vec![20.0, 10.0])]),
                ..Default::default()
            })
            .expect("cut rect");
        let ax2 = client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk2.sketch_index,
                kind: "line".into(),
                points: Some(vec![Some(vec![0.0, -10.0]), Some(vec![0.0, 20.0])]),
                construction: true,
                ..Default::default()
            })
            .expect("axis 2");
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "revolve".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": sk2.sketch_index,
                    "profileIndex": 0,
                    "axisRef": format!("entity/{}", ax2.entity_id),
                    "angle": "180 deg",
                    "operation": "cut",
                    "thinThickness": "2 mm",
                    "thinDirection": "mid-plane"
                }))),
            })
            .expect("thin revolve cut");
    }
    let vols = body_volumes_mm3(&mut files, &mut replay);
    assert_eq!(vols.len(), 1);
    assert_close(vols[0], 16800.0 * PI, "thin revolve cut closed rect");
}

#[test]
fn thin_sweep_closed_circle_arc_open_profile_cut_and_invalid_thickness() {
    // 1. Closed circle thin sweep boss along 90-deg arc path + non-positive thickness rejection
    {
        let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
        {
            let client = Client::new(
                FileHost::new(&mut files, &mut guids, "test")
                    .with_extrusion(&extrude)
                    .with_part_update(&mut replay),
            );
            let prof = client
                .sketch()
                .create(&CreateSketchArgs {
                    plane: "XY".into(),
                    ..Default::default()
                })
                .expect("profile sketch");
            client
                .sketch()
                .add_entity(&AddSketchEntityArgs {
                    sketch_index: prof.sketch_index,
                    kind: "circle".into(),
                    points: Some(vec![Some(vec![0.0, 0.0])]),
                    radius: "10 mm".into(),
                    ..Default::default()
                })
                .expect("profile circle");
            let path = client
                .sketch()
                .create(&CreateSketchArgs {
                    plane: "YZ".into(),
                    ..Default::default()
                })
                .expect("path sketch");
            client
                .sketch()
                .add_entity(&AddSketchEntityArgs {
                    sketch_index: path.sketch_index,
                    kind: "arc".into(),
                    points: Some(vec![
                        Some(vec![40.0, 0.0]),
                        Some(vec![0.0, 0.0]),
                        Some(vec![40.0, 40.0]),
                    ]),
                    ..Default::default()
                })
                .expect("path arc");
            let err = client
                .features()
                .add(&AddFeatureArgs {
                    kind: "sweep".into(),
                    args: JsonValue(Some(json!({
                        "sketchIndex": prof.sketch_index,
                        "profileIndex": 0,
                        "pathSketchIndex": path.sketch_index,
                        "pathIndex": 0,
                        "operation": "new",
                        "thinThickness": "0 mm"
                    }))),
                })
                .expect_err("zero thinThickness must fail");
            assert!(
                err.to_string().contains("thinThickness"),
                "expected thinThickness in error, got: {err}"
            );
            client
                .features()
                .add(&AddFeatureArgs {
                    kind: "sweep".into(),
                    args: JsonValue(Some(json!({
                        "sketchIndex": prof.sketch_index,
                        "profileIndex": 0,
                        "pathSketchIndex": path.sketch_index,
                        "pathIndex": 0,
                        "operation": "new",
                        "thinThickness": "2 mm",
                        "thinDirection": "mid-plane"
                    }))),
                })
                .expect("thin sweep arc pipe");
        }
        let vols = body_volumes_mm3(&mut files, &mut replay);
        assert_eq!(vols.len(), 1);
        assert_close(vols[0], 800.0 * PI * PI, "thin sweep closed circle arc");
    }

    // 2. Open L-profile thin sweep boss along straight line path
    {
        let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
        {
            let client = Client::new(
                FileHost::new(&mut files, &mut guids, "test")
                    .with_extrusion(&extrude)
                    .with_part_update(&mut replay),
            );
            let prof = client
                .sketch()
                .create(&CreateSketchArgs {
                    plane: "XY".into(),
                    ..Default::default()
                })
                .expect("profile sketch");
            for (a, b) in [([0.0, 0.0], [20.0, 0.0]), ([20.0, 0.0], [20.0, 15.0])] {
                client
                    .sketch()
                    .add_entity(&AddSketchEntityArgs {
                        sketch_index: prof.sketch_index,
                        kind: "line".into(),
                        points: Some(vec![Some(vec![a[0], a[1]]), Some(vec![b[0], b[1]])]),
                        ..Default::default()
                    })
                    .expect("profile line");
            }
            let path = client
                .sketch()
                .create(&CreateSketchArgs {
                    plane: "YZ".into(),
                    ..Default::default()
                })
                .expect("path sketch");
            client
                .sketch()
                .add_entity(&AddSketchEntityArgs {
                    sketch_index: path.sketch_index,
                    kind: "line".into(),
                    points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![0.0, 30.0])]),
                    ..Default::default()
                })
                .expect("path line");
            client
                .features()
                .add(&AddFeatureArgs {
                    kind: "sweep".into(),
                    args: JsonValue(Some(json!({
                        "sketchIndex": prof.sketch_index,
                        "profileIndex": 0,
                        "pathSketchIndex": path.sketch_index,
                        "pathIndex": 0,
                        "operation": "new",
                        "thinThickness": "2 mm",
                        "thinDirection": "mid-plane"
                    }))),
                })
                .expect("thin sweep open L");
        }
        let vols = body_volumes_mm3(&mut files, &mut replay);
        assert_eq!(vols.len(), 1);
        assert_close(vols[0], 2100.0, "thin sweep open L");
    }

    // 3. Thin sweep cut into a 40x40x30 mm solid block
    {
        let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
        add_rect_body_mm(
            &mut files,
            &mut guids,
            &mut replay,
            &extrude,
            [-20.0, -20.0, 20.0, 20.0],
            30.0,
        );
        {
            let client = Client::new(
                FileHost::new(&mut files, &mut guids, "test")
                    .with_extrusion(&extrude)
                    .with_part_update(&mut replay),
            );
            let prof = client
                .sketch()
                .create(&CreateSketchArgs {
                    plane: "XY".into(),
                    ..Default::default()
                })
                .expect("profile sketch");
            client
                .sketch()
                .add_entity(&AddSketchEntityArgs {
                    sketch_index: prof.sketch_index,
                    kind: "circle".into(),
                    points: Some(vec![Some(vec![0.0, 0.0])]),
                    radius: "10 mm".into(),
                    ..Default::default()
                })
                .expect("profile circle");
            let path = client
                .sketch()
                .create(&CreateSketchArgs {
                    plane: "YZ".into(),
                    ..Default::default()
                })
                .expect("path sketch");
            client
                .sketch()
                .add_entity(&AddSketchEntityArgs {
                    sketch_index: path.sketch_index,
                    kind: "line".into(),
                    points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![0.0, 20.0])]),
                    ..Default::default()
                })
                .expect("path line");
            client
                .features()
                .add(&AddFeatureArgs {
                    kind: "sweep".into(),
                    args: JsonValue(Some(json!({
                        "sketchIndex": prof.sketch_index,
                        "profileIndex": 0,
                        "pathSketchIndex": path.sketch_index,
                        "pathIndex": 0,
                        "operation": "cut",
                        "thinThickness": "2 mm",
                        "thinDirection": "mid-plane"
                    }))),
                })
                .expect("thin sweep cut");
        }
        let vols = body_volumes_mm3(&mut files, &mut replay);
        assert_eq!(vols.len(), 1);
        assert_close(vols[0], 48000.0 - 800.0 * PI, "thin sweep cut");
    }
}
