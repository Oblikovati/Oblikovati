// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation regression test for #4365: Cut splitting a body into multiple solids.
use crate::part_harness::{TestPart, part_mm};
use oblikovati_api::{
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, BodySetVisibleArgs, CreateSketchArgs},
};
use oblikovati_command_core::SelectorKind;
use serde_json::json;
use std::{collections::BTreeSet, f64::consts::PI};

fn add_circle_sketch(part: &mut TestPart, radius_mm: f64) -> i64 {
    let client = part.client();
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

/// Key, volume, and face keys of each solid body.
fn inspect_solid_bodies_mm3(part: &mut TestPart) -> Vec<(String, f64, BTreeSet<String>)> {
    let volumes = part.body_volumes_mm3();
    let client = part.client();
    let keys = client
        .body()
        .list(&oblikovati_api::json::EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap();
    let topology = client.model().reference_keys().expect("reference keys");
    let faces = topology.bodies.unwrap().into_iter().map(|body| {
        let faces = body.faces.unwrap_or_default();
        faces.into_iter().map(|face| face.key).collect()
    });
    let bodies = keys.into_iter().zip(volumes).zip(faces);
    bodies
        .map(|((body, volume), faces)| (body.key, volume, faces))
        .collect()
}

/// The reference keys of the faces that the window draws.
fn drawn_faces(part: &mut TestPart) -> BTreeSet<String> {
    let snapshot = part.workspace.active_display_snapshot().unwrap().unwrap();
    let hex = |key: &[u8]| key.iter().map(|byte| format!("{byte:02x}")).collect();
    snapshot
        .faces
        .iter()
        .map(|face| hex(&face.face_key))
        .collect()
}

/// The body that a click at `(x, 0)` selects in a view from above, in centimeters.
fn body_below(part: &mut TestPart, x: f64) -> Option<String> {
    let line = [[x, 0.0, 10.0], [0.0, 0.0, -1.0]];
    let all = [([0.0, f64::INFINITY], false)];
    let picked = part
        .workspace
        .pick_active_item(SelectorKind::Body, line, &all, [0.01, 0.0]);
    picked.expect("pick")
}

#[test]
fn thin_annular_extrude_cut_splits_disc_into_two_independent_bodies_4365() {
    let mut part = part_mm();
    let sk_disc = add_circle_sketch(&mut part, 20.0);
    {
        let client = part.client();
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

    let sk_cut = add_circle_sketch(&mut part, 10.0);
    {
        let client = part.client();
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

    let bodies = inspect_solid_bodies_mm3(&mut part);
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

    // The window shows the two bodies, and it does not show or select a hidden one (#4308).
    let all: BTreeSet<String> = bodies[0].2.union(&bodies[1].2).cloned().collect();
    assert_eq!(drawn_faces(&mut part), all);
    assert_eq!(body_below(&mut part, 0.0).as_deref(), Some("body/1"));
    let inner = BodySetVisibleArgs {
        body_index: 1,
        visible: false,
    };
    part.client().body().set_visible(&inner).expect("hide");
    assert_eq!(drawn_faces(&mut part), bodies[0].2);
    assert_eq!(body_below(&mut part, 0.0), None);
    assert_eq!(body_below(&mut part, 1.5).as_deref(), Some("body/0"));
}
