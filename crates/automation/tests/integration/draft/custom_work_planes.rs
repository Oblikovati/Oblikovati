// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for custom work planes as Draft neutral planes (#4222).
use super::harness::{
    TestExtrudeAccess, TestFiles, TestGuids, add_extruded_block_40x20x30_mm,
    current_volume_and_normals, part_workspace_mm,
};
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{
        AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs, CreateWorkAxisArgs,
        CreateWorkPlaneArgs,
    },
};
use oblikovati_automation::{FileHost, PartReplayService};
use serde_json::json;

fn add_extruded_cylinder_r20_h30_mm(
    files: &mut TestFiles,
    guids: &mut TestGuids,
    replay: &mut PartReplayService,
    extrude: &TestExtrudeAccess,
) {
    let client = Client::new(
        FileHost::new(files, guids, "test")
            .with_extrusion(extrude)
            .with_part_update(replay),
    );
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("create XY sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: "20 mm".into(),
            ..Default::default()
        })
        .expect("add R=20 mm circle");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk.sketch_index,
                "profileIndex": 0,
                "distance": "30 mm",
                "operation": "new",
            }))),
        })
        .expect("extrude 30 mm cylinder");
}

#[test]
fn draft_neutral_plane_accepts_fixed_frame_work_plane_at_custom_height() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);

    let plane = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .work_planes()
    .create(&CreateWorkPlaneArgs {
        kind: "fixed-frame".into(),
        origin: Some(vec![0.0, 0.0, 27.0]),
        x_axis: Some(vec![1.0, 0.0, 0.0]),
        y_axis: Some(vec![0.0, 1.0, 0.0]),
        ..Default::default()
    })
    .expect("create fixed-frame work plane at z = 27 mm");
    assert!(plane.healthy);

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
            "neutralPlane": plane.ref_,
            "pullFaceGeom": { "point": [20.0, 10.0, 30.0], "normal": [0.0, 0.0, 1.0] },
            "facesGeom": [{ "point": [40.0, 10.0, 15.0], "normal": [1.0, 0.0, 0.0] }],
            "angle": "10 deg",
        }))),
    })
    .expect("fixed-plane draft with fixed-frame work plane neutralPlane should succeed");
    let reply_json = reply.0.expect("draft reply json");
    assert_eq!(reply_json["kind"], "draft");
    assert_eq!(reply_json["healthy"], true);
    assert_eq!(reply_json["bodies"], 1);

    // Block is 4 x 2 x 3 cm (24 cm^3); neutral plane at z = 2.7 cm splits the 3 cm height into
    // 2.7 cm below and 0.3 cm above, so net volume delta is |0.5*(2.7^2 - 0.3^2)*tan(10°)*2|
    // = 7.2 * tan(10°) cm^3 (strictly distinct from 9.0 * tan(10°) at z = 3.0 cm).
    let expected_delta = (2.7_f64.powi(2) - 0.3_f64.powi(2)) * 10.0_f64.to_radians().tan();
    let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    assert!(
        ((vol_after - 24.0).abs() - expected_delta).abs() < 1e-4,
        "fixed-frame z=27 mm draft: expected |{vol_after} - 24.0| == {expected_delta}"
    );
}

#[test]
fn draft_cylindrical_face_about_offset_work_plane_matches_frustum_volume() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_extruded_cylinder_r20_h30_mm(&mut files, &mut guids, &mut replay, &extrude);

    let (vol_before, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    let expected_cyl = std::f64::consts::PI * 2.0_f64.powi(2) * 3.0;
    assert!(
        (vol_before - expected_cyl).abs() < 1e-4,
        "R=20 H=30 mm cylinder should be {expected_cyl} cm^3, got {vol_before}"
    );

    let plane = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .work_planes()
    .create(&CreateWorkPlaneArgs {
        kind: "plane-offset".into(),
        refs: Some(vec!["origin/plane/xy".into()]),
        offset: "20 mm".into(),
        ..Default::default()
    })
    .expect("create offset work plane at z = 20 mm");
    assert!(plane.healthy);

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
            "neutralPlane": plane.ref_,
            "pullFaceGeom": { "point": [0.0, 0.0, 30.0], "normal": [0.0, 0.0, 1.0] },
            "facesGeom": [{ "point": [20.0, 0.0, 15.0], "normal": [1.0, 0.0, 0.0] }],
            "angle": "10 deg",
        }))),
    })
    .expect("cylindrical draft about offset work plane should succeed");
    let reply_json = reply.0.expect("draft reply json");
    assert_eq!(reply_json["kind"], "draft");
    assert_eq!(reply_json["healthy"], true);
    assert_eq!(reply_json["bodies"], 1);

    // Conical frustum with R = 2 cm at z_0 = 2 cm, H = 3 cm, alpha = 10 deg.
    let tan_a = 10.0_f64.to_radians().tan();
    let frustum_vol = |sign: f64| {
        let r0 = 2.0 + sign * 2.0 * tan_a;
        let r1 = 2.0 - sign * 1.0 * tan_a;
        std::f64::consts::PI * 3.0 / 3.0 * (r0 * r0 + r0 * r1 + r1 * r1)
    };
    let expected_plus = frustum_vol(1.0);
    let expected_minus = frustum_vol(-1.0);
    let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    assert!(
        (vol_after - expected_plus).abs() < 1e-3 || (vol_after - expected_minus).abs() < 1e-3,
        "cylindrical draft about offset z=20 mm plane: got {vol_after}, expected {expected_plus} or {expected_minus}"
    );
}

#[test]
fn draft_neutral_plane_accepts_angle_work_plane() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);

    let plane = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .work_planes()
    .create(&CreateWorkPlaneArgs {
        kind: "line-plane-angle".into(),
        refs: Some(vec!["origin/axis/x".into(), "origin/plane/xy".into()]),
        angle: "10 deg".into(),
        ..Default::default()
    })
    .expect("create angle work plane");
    assert!(plane.healthy);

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
            "neutralPlane": plane.ref_,
            "pullFaceGeom": { "point": [20.0, 10.0, 30.0], "normal": [0.0, 0.0, 1.0] },
            "facesGeom": [{ "point": [40.0, 10.0, 15.0], "normal": [1.0, 0.0, 0.0] }],
            "angle": "5 deg",
        }))),
    })
    .expect("fixed-plane draft with angle work plane neutralPlane should succeed");
    let reply_json = reply.0.expect("draft reply json");
    assert_eq!(reply_json["healthy"], true);
    assert_eq!(reply_json["bodies"], 1);

    let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    assert!(
        (vol_after - 24.0).abs() > 0.1,
        "angle work plane draft should measurably change volume from 24.0 cm^3, got {vol_after}"
    );
}

#[test]
fn draft_unsupported_neutral_plane_kind_names_supported_kinds() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);

    let axis = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .work_axes()
    .create(&CreateWorkAxisArgs {
        kind: "line".into(),
        origin: Some(vec![0.0, 0.0, 0.0]),
        direction: Some(vec![0.0, 0.0, 1.0]),
        ..Default::default()
    })
    .expect("create work axis");

    let gen_before = files.workspace().session(doc).unwrap().generation();
    for bad_plane in ["origin/axis/x", "bogus-plane", axis.ref_.as_str()] {
        let err = Client::new(
            FileHost::new(&mut files, &mut guids, "test")
                .with_extrusion(&extrude)
                .with_part_update(&mut replay),
        )
        .features()
        .add(&AddFeatureArgs {
            kind: "draft".into(),
            args: JsonValue(Some(json!({
                "mode": "fixed-plane",
                "neutralPlane": bad_plane,
                "pullFaceGeom": { "point": [20.0, 10.0, 30.0], "normal": [0.0, 0.0, 1.0] },
                "facesGeom": [{ "point": [40.0, 10.0, 15.0], "normal": [1.0, 0.0, 0.0] }],
                "angle": "5 deg",
            }))),
        })
        .expect_err("unsupported neutralPlane kind must fail");
        let msg = err.to_string();
        for expected in [
            "origin plane",
            "work plane",
            "fixed-frame",
            "offset",
            "angle",
            "planar face",
        ] {
            assert!(
                msg.contains(expected),
                "error for {bad_plane:?} must mention {expected:?}: {msg}"
            );
        }
    }
    assert_eq!(
        files.workspace().session(doc).unwrap().generation(),
        gen_before
    );
}
