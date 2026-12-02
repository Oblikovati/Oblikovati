// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation bridge regression tests for connecting rod 60° flank draft (#4233).
use super::harness::{
    TestExtrudeAccess, TestFiles, TestGuids, current_volume_and_normals, part_workspace_mm,
};
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{
        AddConstraintArgs, AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs,
        CreateWorkPlaneArgs,
    },
};
use oblikovati_automation::{FileHost, PartReplayService};
use serde_json::json;

enum Seg {
    Line([f64; 2], [f64; 2]),
    Arc([f64; 2], [f64; 2], [f64; 2], bool),
}

fn ln(p: [f64; 2], q: [f64; 2]) -> Seg {
    Seg::Line(p, q)
}

fn arc(c0: [f64; 2], p: [f64; 2], q: [f64; 2]) -> Seg {
    Seg::Arc(c0, p, q, true)
}

fn add_sketch(
    files: &mut TestFiles,
    guids: &mut TestGuids,
    replay: &mut PartReplayService,
    extrude: &TestExtrudeAccess,
    line_kind: &str,
    segs: &[Seg],
) -> i64 {
    let client = Client::new(
        FileHost::new(files, guids, "test")
            .with_extrusion(extrude)
            .with_part_update(replay),
    );
    let wp = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(vec![0.0, 0.0, 0.0]),
            x_axis: Some(vec![0.0, 1.0, 0.0]),
            y_axis: Some(vec![0.0, 0.0, -1.0]),
            ..Default::default()
        })
        .expect("create rod sketch work plane");
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp.index)),
            ..Default::default()
        })
        .expect("create rod sketch");
    let mut nodes: Vec<([f64; 2], Vec<u64>)> = Vec::new();
    let mut keep = |pid: u64, xy: [f64; 2]| {
        if let Some((_, ids)) = nodes
            .iter_mut()
            .find(|(pos, _)| (pos[0] - xy[0]).abs() < 1e-5 && (pos[1] - xy[1]).abs() < 1e-5)
        {
            ids.push(pid);
        } else {
            nodes.push((xy, vec![pid]));
        }
    };
    for seg in segs {
        match *seg {
            Seg::Line(p, q) => {
                let r = client
                    .sketch()
                    .add_entity(&AddSketchEntityArgs {
                        sketch_index: sk.sketch_index,
                        kind: line_kind.into(),
                        points: Some(vec![Some(p.to_vec()), Some(q.to_vec())]),
                        ..Default::default()
                    })
                    .expect("add line");
                if let Some(ids) = r.point_i_ds {
                    keep(ids[0], p);
                    keep(ids[1], q);
                }
            }
            Seg::Arc(c0, p, q, ccw) => {
                let r = client
                    .sketch()
                    .add_entity(&AddSketchEntityArgs {
                        sketch_index: sk.sketch_index,
                        kind: "arc".into(),
                        variant: "centerStartEnd".into(),
                        points: Some(vec![Some(c0.to_vec()), Some(p.to_vec()), Some(q.to_vec())]),
                        ccw,
                        ..Default::default()
                    })
                    .expect("add arc");
                if let Some(ids) = r.point_i_ds {
                    keep(ids[0], c0);
                    keep(ids[1], p);
                    keep(ids[2], q);
                }
            }
        }
    }
    for (_, ids) in nodes {
        for &other in &ids[1..] {
            client
                .constrain()
                .add(&AddConstraintArgs {
                    sketch_index: sk.sketch_index,
                    kind: "coincident".into(),
                    entities: Some(vec![ids[0], other]),
                    ..Default::default()
                })
                .expect("add coincident");
        }
    }
    sk.sketch_index
}

fn build_rod_3_features(
    files: &mut TestFiles,
    guids: &mut TestGuids,
    replay: &mut PartReplayService,
    extrude: &TestExtrudeAccess,
    line_kind: &str,
) {
    let s1 = add_sketch(
        files,
        guids,
        replay,
        extrude,
        line_kind,
        &[
            arc(
                [62.391293, 113.039673],
                [15.834015, 132.411642],
                [12.0, 111.15],
            ),
            ln([12.0, 111.15], [13.5, 71.15]),
            arc([80.027701, 73.644789], [13.5, 71.15], [42.0, 19.0]),
            ln([42.0, -28.0], [42.0, 19.0]),
            ln([27.5, -28.0], [42.0, -28.0]),
            arc([0.0, 32.020833], [-27.5, -28.0], [27.5, -28.0]),
            ln([-27.5, -28.0], [-42.0, -28.0]),
            ln([-42.0, -28.0], [-42.0, 19.0]),
            arc([-80.027701, 73.644789], [-42.0, 19.0], [-13.5, 71.15]),
            ln([-12.0, 111.15], [-13.5, 71.15]),
            arc(
                [-62.391293, 113.039673],
                [-12.0, 111.15],
                [-15.834015, 132.411642],
            ),
            arc(
                [0.0, 139.0],
                [15.834015, 132.411642],
                [-15.834015, 132.411642],
            ),
        ],
    );
    let s2 = add_sketch(
        files,
        guids,
        replay,
        extrude,
        line_kind,
        &[
            arc([0.0, 32.020833], [-27.5, -28.0], [27.5, -28.0]),
            ln([27.5, -28.0], [42.0, -28.0]),
            ln([42.0, -28.0], [42.0, 19.0]),
            arc([80.027701, 73.644789], [36.815847, 23.0], [42.0, 19.0]),
            ln([-36.815847, 23.0], [36.815847, 23.0]),
            arc([-80.027701, 73.644789], [-42.0, 19.0], [-36.815847, 23.0]),
            ln([-42.0, 19.0], [-42.0, -28.0]),
            ln([-27.5, -28.0], [-42.0, -28.0]),
        ],
    );
    let s3 = add_sketch(
        files,
        guids,
        replay,
        extrude,
        line_kind,
        &[
            arc([80.027701, 73.644789], [29.869298, 29.869298], [42.0, 19.0]),
            ln([42.0, -28.0], [42.0, 19.0]),
            ln([27.5, -28.0], [42.0, -28.0]),
            arc([0.0, 32.020833], [-27.5, -28.0], [27.5, -28.0]),
            ln([-27.5, -28.0], [-42.0, -28.0]),
            ln([-42.0, -28.0], [-42.0, 19.0]),
            arc(
                [-80.027701, 73.644789],
                [-42.0, 19.0],
                [-29.869298, 29.869298],
            ),
            ln([0.0, 0.0], [-29.869298, 29.869298]),
            ln([0.0, 0.0], [29.869298, 29.869298]),
        ],
    );

    let client = Client::new(
        FileHost::new(files, guids, "test")
            .with_extrusion(extrude)
            .with_part_update(replay),
    );
    for (sk, dist, op, taper) in [
        (s1, "3.5 mm", "new", None),
        (s2, "8.0 mm", "join", None),
        (s3, "19.4 mm", "join", Some("-4 deg")),
    ] {
        let mut args = json!({
            "sketchIndex": sk,
            "profileIndex": 0,
            "extent": "mid-plane",
            "distance": dist,
            "operation": op,
            "direction": "positive",
        });
        if let Some(t) = taper {
            args["taper"] = json!(t);
        }
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: JsonValue(Some(args)),
            })
            .expect("extrude rod feature");
    }
}

#[test]
fn connecting_rod_flank_draft_via_bridge_matches_expected_volume_and_accepts_tangent_propagation() {
    // 1. Exact connecting rod (polyline avoids 2.15° vertical-line auto-inference on Schizzo2).
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    build_rod_3_features(&mut files, &mut guids, &mut replay, &extrude, "polyline");
    let (vol_before, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    assert!(
        (vol_before - 95.7762).abs() < 0.01,
        "expected exact 3-feature rod volume 95.7762 cm3, got {vol_before:.6}"
    );
    let reply = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "draft".into(),
        args: JsonValue(Some(json!({
            "mode": "fixed-plane",
            "angle": "60 deg",
            "facesGeom": [
                { "point": [5.7, 14.93, -14.37] },
                { "point": [5.7, -14.93, -14.37] }
            ],
            "pullFaceGeom": { "point": [9.7, 0.0, 10.0] },
            "flipDirection": false
        }))),
    })
    .expect("verbatim step-3 bridge draft must succeed");
    assert_eq!(reply.0.as_ref().unwrap()["healthy"], true);
    let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    assert!(
        ((vol_after - vol_before) - 2.9292).abs() < 0.01,
        "AC1: expected ΔV = +2.9292 cm3 (±0.01), got {:+.6} cm3",
        vol_after - vol_before
    );

    // 2. Explicit tangentPropagation: false is accepted by schema validation and produces the same ΔV.
    let (mut files2, doc2, mut guids2, mut replay2, extrude2) = part_workspace_mm();
    build_rod_3_features(
        &mut files2,
        &mut guids2,
        &mut replay2,
        &extrude2,
        "polyline",
    );
    let (vol2_before, _) = current_volume_and_normals(&mut files2, doc2, &mut replay2);
    let reply2 = Client::new(
        FileHost::new(&mut files2, &mut guids2, "test")
            .with_extrusion(&extrude2)
            .with_part_update(&mut replay2),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "draft".into(),
        args: JsonValue(Some(json!({
            "mode": "fixed-plane",
            "angle": "60 deg",
            "facesGeom": [
                { "point": [5.7, 14.93, -14.37] },
                { "point": [5.7, -14.93, -14.37] }
            ],
            "pullFaceGeom": { "point": [9.7, 0.0, 10.0] },
            "flipDirection": false,
            "tangentPropagation": false
        }))),
    })
    .expect("explicit tangentPropagation: false must be accepted");
    assert_eq!(reply2.0.as_ref().unwrap()["healthy"], true);
    let (vol2_after, _) = current_volume_and_normals(&mut files2, doc2, &mut replay2);
    assert!(
        ((vol2_after - vol2_before) - 2.9292).abs() < 0.01,
        "AC1/AC3: expected ΔV = +2.9292 cm3 with tangentPropagation=false, got {:+.6} cm3",
        vol2_after - vol2_before
    );
}

#[test]
fn connecting_rod_fallback_and_four_face_draft_and_readable_error() {
    // 1. Inferred-line rod (matches build_rod.py, 95.7567 cm3) triggers analytic draft fallback:
    //    must NOT clip against the opposing -X flank (previously gave +0.431 cm3).
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    build_rod_3_features(&mut files, &mut guids, &mut replay, &extrude, "line");
    let (vol_before, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "draft".into(),
        args: JsonValue(Some(json!({
            "mode": "fixed-plane",
            "angle": "60 deg",
            "facesGeom": [
                { "point": [5.7, 14.93, -14.37] },
                { "point": [5.7, -14.93, -14.37] }
            ],
            "pullFaceGeom": { "point": [9.7, 0.0, 10.0] },
            "flipDirection": false
        }))),
    })
    .expect("fallback 2-face draft must succeed");
    let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    assert!(
        (vol_after - 98.7054).abs() < 0.01,
        "expected drafted volume ~98.7054 cm3 (was ~96.188 cm3 / +0.431), got {vol_after:.6} (ΔV={:+.6})",
        vol_after - vol_before
    );

    // 2. AC2: 4-face call (2 flanks + 2 cones) with default tangentPropagation: true succeeds via fallback.
    let (mut files4, doc4, mut guids4, mut replay4, extrude4) = part_workspace_mm();
    build_rod_3_features(
        &mut files4,
        &mut guids4,
        &mut replay4,
        &extrude4,
        "polyline",
    );
    let (vol4_before, _) = current_volume_and_normals(&mut files4, doc4, &mut replay4);
    let reply4 = Client::new(
        FileHost::new(&mut files4, &mut guids4, "test")
            .with_extrusion(&extrude4)
            .with_part_update(&mut replay4),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "draft".into(),
        args: JsonValue(Some(json!({
            "mode": "fixed-plane",
            "angle": "60 deg",
            "facesGeom": [
                { "point": [5.7, 14.93, -14.37] },
                { "point": [5.7, -14.93, -14.37] },
                { "point": [5.73, 35.78, -24.17] },
                { "point": [5.73, -35.78, -24.17] }
            ],
            "pullFaceGeom": { "point": [9.7, 0.0, 10.0] },
            "flipDirection": false
        }))),
    })
    .expect("AC2: 4-face draft (2 flanks + 2 cones) must succeed");
    assert_eq!(reply4.0.as_ref().unwrap()["healthy"], true);
    let (vol4_after, _) = current_volume_and_normals(&mut files4, doc4, &mut replay4);
    assert!(
        vol4_after - vol4_before > 5.0,
        "expected 4-face draft ΔV > 5.0 cm3, got {:+.6}",
        vol4_after - vol4_before
    );

    // 3. AC2: Genuinely unbuildable self-intersecting inward 60° draft reports readable text, NEVER raw bytes.
    let (mut files_err, _, mut guids_err, mut replay_err, extrude_err) = part_workspace_mm();
    build_rod_3_features(
        &mut files_err,
        &mut guids_err,
        &mut replay_err,
        &extrude_err,
        "polyline",
    );
    let err = Client::new(
        FileHost::new(&mut files_err, &mut guids_err, "test")
            .with_extrusion(&extrude_err)
            .with_part_update(&mut replay_err),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "draft".into(),
        args: JsonValue(Some(json!({
            "mode": "fixed-plane",
            "angle": "60 deg",
            "facesGeom": [
                { "point": [5.7, 14.93, -14.37] },
                { "point": [5.7, -14.93, -14.37] }
            ],
            "pullFaceGeom": { "point": [9.7, 0.0, 10.0] },
            "flipDirection": true
        }))),
    })
    .expect_err("self-intersecting inward 60° draft must fail");
    let msg = err.to_string();
    assert!(
        !msg.contains("[102, 97,") && !msg.contains("[115, 107,"),
        "AC2: draft error must never dump raw byte arrays, got: {msg}"
    );
    assert!(
        msg.contains("mm")
            && (msg.contains("failing edge")
                || msg.contains("failing face")
                || msg.contains("face#")),
        "AC2: draft error must report readable face/edge location in mm, got: {msg}"
    );
}
