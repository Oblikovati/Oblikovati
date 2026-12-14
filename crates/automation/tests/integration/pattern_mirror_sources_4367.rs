// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation tests for #4367: pattern and mirror accept revolve, sweep, and mirror sources.
use oblikovati_api::{
    client::{Caller, Client},
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs},
};
use oblikovati_automation::FileHost;
use serde_json::json;
use std::f64::consts::PI;

use crate::combine_and_thin_feature::{assert_close, body_volumes_mm3};
use crate::draft_harness::part_workspace_mm;

const DISC_VOL_MM3: f64 = 4500.0 * PI;
const REV_CUT_VOL_MM3: f64 = 2.0 * PI * PI;
const SWEEP_ADD_VOL_MM3: f64 = 28.0 * PI;
const EXTRUDE_CUT_VOL_MM3: f64 = 80.0;

#[derive(Clone, Copy)]
enum SourceKind {
    RevolveCut,
    SweepJoin,
    MirroredCut,
}

fn add_feature_name<T: Caller>(client: &Client<T>, kind: &str, args: serde_json::Value) -> String {
    let reply = client
        .features()
        .add(&AddFeatureArgs {
            kind: kind.into(),
            args: JsonValue(Some(args)),
        })
        .unwrap_or_else(|err| panic!("add_feature({kind}) failed: {err}"));
    reply
        .0
        .as_ref()
        .and_then(|v| v.get("name"))
        .and_then(|v| v.as_str())
        .expect("feature name in reply")
        .to_string()
}

fn add_disc<T: Caller>(client: &Client<T>) {
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("disc sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: "30 mm".into(),
            ..Default::default()
        })
        .expect("disc circle");
    add_feature_name(
        client,
        "extrude",
        json!({
            "sketchIndex": sk.sketch_index,
            "profileIndex": 0,
            "distance": "5 mm",
            "operation": "new"
        }),
    );
}

fn add_revolve_cut<T: Caller>(client: &Client<T>) -> String {
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XZ".into(),
            ..Default::default()
        })
        .expect("revolve sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "circle".into(),
            // Plane XZ has y_axis = -Z, so model z = +5 mm is sketch v = -5 mm.
            points: Some(vec![Some(vec![17.0, -5.0])]),
            radius: "1 mm".into(),
            ..Default::default()
        })
        .expect("revolve circle");
    let axis = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "line".into(),
            points: Some(vec![Some(vec![15.0, 0.0]), Some(vec![15.0, -10.0])]),
            construction: true,
            ..Default::default()
        })
        .expect("revolve axis");
    add_feature_name(
        client,
        "revolve",
        json!({
            "sketchIndex": sk.sketch_index,
            "profileIndex": 0,
            "axisRef": format!("entity/{}", axis.entity_id),
            "angle": "360 deg",
            "operation": "cut"
        }),
    )
}

fn add_sweep_join<T: Caller>(client: &Client<T>) -> String {
    let prof = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("sweep profile sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: prof.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![20.0, 0.0])]),
            radius: "2 mm".into(),
            ..Default::default()
        })
        .expect("sweep profile circle");
    let path = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XZ".into(),
            ..Default::default()
        })
        .expect("sweep path sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: path.sketch_index,
            kind: "line".into(),
            // Plane XZ has y_axis = -Z, so sweeping +12 mm in +Z is v = -12 mm.
            points: Some(vec![Some(vec![20.0, 0.0]), Some(vec![20.0, -12.0])]),
            ..Default::default()
        })
        .expect("sweep path line");
    add_feature_name(
        client,
        "sweep",
        json!({
            "sketchIndex": prof.sketch_index,
            "profileIndex": 0,
            "pathSketchIndex": path.sketch_index,
            "pathIndex": 0,
            "operation": "join"
        }),
    )
}

fn add_mirrored_extrude_cut<T: Caller>(client: &Client<T>) -> String {
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("cut sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(vec![10.0, 6.0]), Some(vec![14.0, 10.0])]),
            ..Default::default()
        })
        .expect("cut rect");
    let cut = add_feature_name(
        client,
        "extrude",
        json!({
            "sketchIndex": sk.sketch_index,
            "profileIndex": 0,
            "distance": "5 mm",
            "operation": "cut"
        }),
    );
    add_feature_name(
        client,
        "mirror",
        json!({
            "mode": "features",
            "sourceFeatures": [cut],
            "origin": [0.0, 0.0, 0.0],
            "normal": [1.0, 0.0, 0.0]
        }),
    )
}

fn run_case(
    source_kind: SourceKind,
    downstream_kind: &str,
    downstream_args: fn(&str) -> serde_json::Value,
    expected_mm3: f64,
    label: &str,
) {
    let (mut files, _doc, mut guids, mut replay, extrude) = part_workspace_mm();
    {
        let client = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        );
        add_disc(&client);
        let src = match source_kind {
            SourceKind::RevolveCut => add_revolve_cut(&client),
            SourceKind::SweepJoin => add_sweep_join(&client),
            SourceKind::MirroredCut => add_mirrored_extrude_cut(&client),
        };
        add_feature_name(&client, downstream_kind, downstream_args(&src));
    }
    let vols = body_volumes_mm3(&mut files, &mut replay);
    assert_eq!(vols.len(), 1, "{label}: expected 1 solid body");
    assert_close(vols[0], expected_mm3, label);
}

fn circ_4_args(src: &str) -> serde_json::Value {
    json!({
        "sourceFeatures": [src],
        "count": 4,
        "angle": "360 deg",
        "axisPoint": [0.0, 0.0, 0.0],
        "axisDir": [0.0, 0.0, 1.0]
    })
}

fn rect_y_args(src: &str) -> serde_json::Value {
    json!({
        "sourceFeatures": [src],
        "countX": 2,
        "countY": 1,
        "stepX": [0.0, 1.0, 0.0]
    })
}

fn mirror_yz_args(src: &str) -> serde_json::Value {
    json!({
        "mode": "features",
        "sourceFeatures": [src],
        "origin": [0.0, 0.0, 0.0],
        "normal": [1.0, 0.0, 0.0]
    })
}

#[test]
fn revolve_cut_pattern_and_mirror_automation_4367() {
    run_case(
        SourceKind::RevolveCut,
        "patternCircular",
        circ_4_args,
        DISC_VOL_MM3 - 4.0 * REV_CUT_VOL_MM3,
        "revolve->patternCircular",
    );
    run_case(
        SourceKind::RevolveCut,
        "patternRectangular",
        rect_y_args,
        DISC_VOL_MM3 - 2.0 * REV_CUT_VOL_MM3,
        "revolve->patternRectangular",
    );
    run_case(
        SourceKind::RevolveCut,
        "mirror",
        mirror_yz_args,
        DISC_VOL_MM3 - 2.0 * REV_CUT_VOL_MM3,
        "revolve->mirror",
    );
}

#[test]
fn sweep_join_pattern_and_mirror_automation_4367() {
    run_case(
        SourceKind::SweepJoin,
        "patternCircular",
        circ_4_args,
        DISC_VOL_MM3 + 4.0 * SWEEP_ADD_VOL_MM3,
        "sweep->patternCircular",
    );
    run_case(
        SourceKind::SweepJoin,
        "patternRectangular",
        rect_y_args,
        DISC_VOL_MM3 + 2.0 * SWEEP_ADD_VOL_MM3,
        "sweep->patternRectangular",
    );
    run_case(
        SourceKind::SweepJoin,
        "mirror",
        mirror_yz_args,
        DISC_VOL_MM3 + 2.0 * SWEEP_ADD_VOL_MM3,
        "sweep->mirror",
    );
}

#[test]
fn mirror_feature_pattern_and_mirror_automation_4367() {
    run_case(
        SourceKind::MirroredCut,
        "mirror",
        |src| {
            json!({
                "mode": "features",
                "sourceFeatures": [src],
                "origin": [0.0, 0.0, 0.0],
                "normal": [0.0, 1.0, 0.0]
            })
        },
        DISC_VOL_MM3 - 3.0 * EXTRUDE_CUT_VOL_MM3,
        "mirror->mirror",
    );
    run_case(
        SourceKind::MirroredCut,
        "patternCircular",
        |src| {
            json!({
                "sourceFeatures": [src],
                "count": 2,
                "angle": "180 deg",
                "axisPoint": [0.0, 0.0, 0.0],
                "axisDir": [0.0, 0.0, 1.0]
            })
        },
        DISC_VOL_MM3 - 3.0 * EXTRUDE_CUT_VOL_MM3,
        "mirror->patternCircular",
    );
    run_case(
        SourceKind::MirroredCut,
        "patternRectangular",
        |src| {
            json!({
                "sourceFeatures": [src],
                "countX": 2,
                "countY": 1,
                "stepX": [0.0, -1.6, 0.0]
            })
        },
        DISC_VOL_MM3 - 3.0 * EXTRUDE_CUT_VOL_MM3,
        "mirror->patternRectangular",
    );
}
