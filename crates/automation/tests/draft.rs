// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for `features.add` `"draft"` and `features.list` (#4218).
use oblikovati_api::{client::Client, json::JsonValue, wire::AddFeatureArgs};
use oblikovati_automation::FileHost;
use serde_json::json;

#[path = "draft/connecting_rod.rs"]
mod connecting_rod;
#[path = "draft/custom_work_planes.rs"]
mod custom_work_planes;
#[path = "draft/harness.rs"]
mod harness;
use harness::{add_extruded_block_40x20x30_mm, current_volume_and_normals, part_workspace_mm};

#[test]
fn draft_schema_is_listed_and_rejects_unknown_keys() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    let listed = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .features()
    .list()
    .expect("features.list")
    .kinds
    .expect("kinds");

    let draft = listed
        .iter()
        .find(|info| info.kind == "draft")
        .expect("draft kind must be listed");
    let schema = draft.schema.0.as_ref().expect("draft schema");
    let props = schema["properties"].as_object().expect("properties");
    for key in [
        "mode",
        "faceRefs",
        "facesGeom",
        "pullDirection",
        "pullDirectionGeom",
        "pullFaceGeom",
        "partingTool",
        "partingFaceGeom",
        "angle",
        "angleMode",
        "flipDirection",
        "automaticBlending",
        "tangentPropagation",
    ] {
        assert!(props.contains_key(key), "missing draft schema key {key}");
    }
    let modes = props["mode"]["enum"].as_array().expect("mode enum");
    assert!(modes.iter().any(|v| v == "fixed-edge"));
    assert!(modes.iter().any(|v| v == "fixed-plane"));
    assert!(modes.iter().any(|v| v == "parting-line"));

    let gen_before = files.workspace().session(doc).unwrap().generation();
    let err = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "draft".into(),
        args: JsonValue(Some(json!({ "bogusDraftKey": 123 }))),
    })
    .expect_err("unknown draft key must be rejected");
    assert!(err.to_string().contains("bogusDraftKey"), "{err}");
    assert_eq!(
        files.workspace().session(doc).unwrap().generation(),
        gen_before
    );
}

#[test]
fn draft_extruded_block_with_geom_face_selection_verifies_volume_and_face_angle() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);

    let (vol_before, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    assert!(
        (vol_before - 24.0).abs() < 1e-5,
        "40x20x30 mm block should be 24 cm^3, got {vol_before}"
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
            "mode": "fixed-edge",
            "pullDirectionGeom": { "point": [20.0, 10.0, 30.0], "normal": [0.0, 0.0, 1.0] },
            "facesGeom": [{ "point": [40.0, 10.0, 15.0], "normal": [1.0, 0.0, 0.0] }],
            "angle": "5 deg",
            "automaticBlending": true,
        }))),
    })
    .expect("features.add draft should succeed");
    let reply_json = reply.0.expect("draft reply json");
    assert_eq!(reply_json["kind"], "draft");
    assert_eq!(reply_json["healthy"], true);
    assert_eq!(reply_json["bodies"], 1);

    // Drafting the x = 40 mm face (height 3 cm, width 2 cm) by 5 deg adds or removes
    // the exact triangular prism wedge: 0.5 * 3 * (3 * tan(5°)) * 2 = 9 * tan(5°) cm^3.
    let expected_wedge = 9.0 * 5.0_f64.to_radians().tan();
    let (vol_after, normals) = current_volume_and_normals(&mut files, doc, &mut replay);
    assert!(
        ((vol_after - vol_before).abs() - expected_wedge).abs() < 1e-4,
        "expected |{vol_after} - {vol_before}| == {expected_wedge}"
    );

    // Verify the drafted face normal is tilted by exactly 5 deg from +X toward ±Z.
    let drafted_normal = normals
        .iter()
        .find(|n| n[0] > 0.9 && n[2].abs() > 0.05)
        .expect("expected a drafted +X face with non-zero Z tilt");
    let angle_deg = drafted_normal[0].clamp(-1.0, 1.0).acos().to_degrees();
    assert!(
        (angle_deg - 5.0).abs() < 1e-3,
        "expected drafted face angle 5.0 deg, got {angle_deg} deg (normal={drafted_normal:?})"
    );
}

#[test]
fn draft_supports_fixed_plane_parting_line_flip_and_angle_expressions() {
    // 1. FixedPlane with pullDirection vector [0, 0, 1], centroid alias, and bare numeric angle 5 (= 5 deg).
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);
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
            "pullDirection": [0.0, 0.0, 1.0],
            "facesGeom": [{ "centroid": [40.0, 10.0, 15.0], "normal": [1.0, 0.0, 0.0] }],
            "angle": 5,
        }))),
    })
    .expect("fixed-plane draft with vector pullDirection and numeric angle");
    let (vol_pos, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    let expected_wedge_5 = 9.0 * 5.0_f64.to_radians().tan();
    assert!(
        ((vol_pos - 24.0).abs() - expected_wedge_5).abs() < 1e-4,
        "fixed-plane 5 deg: vol={vol_pos}, wedge={expected_wedge_5}"
    );

    // 2. Flip direction reverses the volume delta sign.
    let (mut files2, doc2, mut guids2, mut replay2, extrude2) = part_workspace_mm();
    add_extruded_block_40x20x30_mm(&mut files2, &mut guids2, &mut replay2, &extrude2);
    Client::new(
        FileHost::new(&mut files2, &mut guids2, "test")
            .with_extrusion(&extrude2)
            .with_part_update(&mut replay2),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "draft".into(),
        args: JsonValue(Some(json!({
            "mode": "fixed-plane",
            "pullDirection": [0.0, 0.0, 1.0],
            "facesGeom": [{ "point": [40.0, 10.0, 15.0], "normal": [1.0, 0.0, 0.0] }],
            "angle": "5 deg",
            "flipDirection": true,
        }))),
    })
    .expect("flipped fixed-plane draft");
    let (vol_flipped, _) = current_volume_and_normals(&mut files2, doc2, &mut replay2);
    assert!(
        ((vol_flipped - 24.0).abs() - expected_wedge_5).abs() < 1e-4,
        "flipped 5 deg: vol={vol_flipped}"
    );
    assert!(
        (vol_pos - 24.0) * (vol_flipped - 24.0) < 0.0,
        "flipDirection should reverse volume delta sign: pos={vol_pos}, flipped={vol_flipped}"
    );

    // 3. Parting-line mode with pullFaceGeom, origin plane partingTool, and parameter expression angle.
    let (mut files3, doc3, mut guids3, mut replay3, extrude3) = part_workspace_mm();
    add_extruded_block_40x20x30_mm(&mut files3, &mut guids3, &mut replay3, &extrude3);
    Client::new(
        FileHost::new(&mut files3, &mut guids3, "test")
            .with_extrusion(&extrude3)
            .with_part_update(&mut replay3),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "draft".into(),
        args: JsonValue(Some(json!({
            "mode": "parting-line",
            "pullFaceGeom": { "point": [20.0, 10.0, 30.0], "normal": [0.0, 0.0, 1.0] },
            "partingTool": "origin/plane/xz",
            "facesGeom": [{ "point": [40.0, 10.0, 15.0], "normal": [1.0, 0.0, 0.0] }],
            "angle": "draft_a",
            "angleMode": "relative",
        }))),
    })
    .expect("parting-line draft with parameter expression angle");
    let (vol_parting, _) = current_volume_and_normals(&mut files3, doc3, &mut replay3);
    let expected_wedge_4 = 9.0 * 4.0_f64.to_radians().tan();
    assert!(
        ((vol_parting - 24.0).abs() - expected_wedge_4).abs() < 1e-4,
        "parting-line 4 deg: vol={vol_parting}, wedge={expected_wedge_4}"
    );
}

#[test]
fn draft_refuses_unmatched_geom_selector_with_point_and_normal_in_error() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);
    let gen_before = files.workspace().session(doc).unwrap().generation();

    // Point far away from the block.
    let err = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "draft".into(),
        args: JsonValue(Some(json!({
            "pullDirection": [0.0, 0.0, 1.0],
            "facesGeom": [{ "point": [999.0, 888.0, 777.0], "normal": [1.0, 0.0, 0.0] }],
            "angle": "5 deg",
        }))),
    })
    .expect_err("unmatched facesGeom must fail");
    let msg = err.to_string();
    assert!(
        msg.contains("999.0") && msg.contains("888.0") && msg.contains("777.0"),
        "error must include point: {msg}"
    );
    assert!(
        msg.contains("1.0, 0.0, 0.0") && msg.contains("mm"),
        "error must include normal and length unit: {msg}"
    );

    // Point on the infinite plane x = 40 mm but outside the bounded face.
    let err_outside = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "draft".into(),
        args: JsonValue(Some(json!({
            "pullDirection": [0.0, 0.0, 1.0],
            "facesGeom": [{ "point": [40.0, 500.0, 500.0], "normal": [1.0, 0.0, 0.0] }],
            "angle": "5 deg",
        }))),
    })
    .expect_err("off-face point on infinite plane must fail");
    assert!(
        err_outside.to_string().contains("500.0"),
        "error must include point: {err_outside}"
    );

    // Unmatched pullDirectionGeom.
    let err_pull = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "draft".into(),
        args: JsonValue(Some(json!({
            "pullDirectionGeom": { "point": [123.0, 456.0, 789.0], "normal": [0.0, 0.0, 1.0] },
            "facesGeom": [{ "point": [40.0, 10.0, 15.0], "normal": [1.0, 0.0, 0.0] }],
            "angle": "5 deg",
        }))),
    })
    .expect_err("unmatched pullDirectionGeom must fail");
    let pull_msg = err_pull.to_string();
    assert!(
        pull_msg.contains("123.0") && pull_msg.contains("0.0, 0.0, 1.0"),
        "pull error must include point and normal: {pull_msg}"
    );

    assert_eq!(
        files.workspace().session(doc).unwrap().generation(),
        gen_before,
        "rejected draft calls must not mutate document generation"
    );
}
