// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation regression test for #4365: Cut splitting a body into multiple solids.
use crate::draft_harness as harness;
use harness::{TestExtrudeAccess, TestFiles, TestGuids, part_workspace_mm};
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs},
};
use oblikovati_automation::{FileHost, PartReplayService, PartUpdateAccess};
use serde_json::json;
use std::{collections::BTreeSet, f64::consts::PI};

fn add_circle_sketch(
    files: &mut TestFiles,
    guids: &mut TestGuids,
    replay: &mut PartReplayService,
    extrude: &TestExtrudeAccess,
    radius_mm: f64,
) -> i64 {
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
        .expect("create xy sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: format!("{radius_mm} mm"),
            ..Default::default()
        })
        .expect("add circle");
    sk.sketch_index
}

fn inspect_solid_bodies_mm3(
    files: &mut TestFiles,
    replay: &mut PartReplayService,
) -> Vec<(Vec<u8>, f64, BTreeSet<Vec<u8>>)> {
    let doc = files.workspace().active_document().expect("active doc");
    replay.ensure_part(files, doc).expect("ensure part");
    let eval = replay.current_part(files, doc).expect("eval part");
    let guid = files.workspace().identity(doc).unwrap().internal_name;
    let history = files.workspace().session(doc).unwrap().history();
    eval.ordered_bodies()
        .filter(|body| !body.is_surface())
        .map(|body| {
            let key = body.body_reference_key(history, guid).unwrap().to_vec();
            let vol_mm3 = body.volume(history, guid).unwrap() * 1000.0;
            let faces = body
                .face_reference_keys(history, guid)
                .unwrap()
                .into_iter()
                .collect();
            (key, vol_mm3, faces)
        })
        .collect()
}

#[test]
fn thin_annular_extrude_cut_splits_disc_into_two_independent_bodies_4365() {
    let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
    let sk_disc = add_circle_sketch(&mut files, &mut guids, &mut replay, &extrude, 20.0);
    {
        let client = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        );
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": sk_disc,
                    "profileIndex": 0,
                    "distance": "10 mm",
                    "operation": "new"
                }))),
            })
            .expect("extrude base disc");
    }

    let sk_cut = add_circle_sketch(&mut files, &mut guids, &mut replay, &extrude, 10.0);
    {
        let client = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        );
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: JsonValue(Some(json!({
                    "sketchIndex": sk_cut,
                    "profileIndex": 0,
                    "distance": "10 mm",
                    "operation": "cut",
                    "thinThickness": "1 mm",
                    "thinDirection": "mid-plane"
                }))),
            })
            .expect("annular thin cut splitting disc into 2 solids must succeed");
    }

    let bodies = inspect_solid_bodies_mm3(&mut files, &mut replay);
    assert_eq!(bodies.len(), 2, "expected 2 solid bodies after annular cut");
    assert_ne!(bodies[0].0, bodies[1].0, "body keys must be distinct");
    assert!(
        bodies[0].2.is_disjoint(&bodies[1].2),
        "face keys across split solids must be disjoint"
    );

    let expected_outer = PI * (20.0_f64.powi(2) - 10.5_f64.powi(2)) * 10.0;
    let expected_inner = PI * 9.5_f64.powi(2) * 10.0;
    assert!(
        (bodies[0].1 - expected_outer).abs() < 1.0,
        "outer ring volume={} mm^3, expected={expected_outer}",
        bodies[0].1
    );
    assert!(
        (bodies[1].1 - expected_inner).abs() < 1.0,
        "inner disc volume={} mm^3, expected={expected_inner}",
        bodies[1].1
    );
}
