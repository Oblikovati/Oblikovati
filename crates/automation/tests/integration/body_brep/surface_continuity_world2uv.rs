// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation tests for:
//! - Gap 17 (`#4256`): `body.list` returning `faceKeys` compatible with `body.faceEvaluate`,
//!   and `surface.worldToUv` (single point & batch points).
//! - Gap 19 (`#4254`): `surface.continuity` measuring G0/G1/G2 before and after `alignSurface`.

use super::*;
use oblikovati_automation::{METHOD_SURFACE_CONTINUITY, METHOD_SURFACE_WORLD_TO_UV};
use oblikovati_model::surfacing::NurbsCurve3D;

fn setup_surfacing_part() -> (TestFiles, TestGuids, PartReplayService, TestExtrudeAccess) {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(0);
    let contents = format!("schemaVersion: 2\ndocumentType: {}\n", DOCUMENT_PART.0);
    let package = DocumentPackage::decode(contents.as_bytes()).unwrap();
    let _ = files
        .create(
            Path::new("/fixtures/surface_continuity_world2uv.obk"),
            package,
            SilentObserver,
            "test",
            &mut guids,
        )
        .unwrap();
    let policy = PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1e-9,
            sew: 1e-4,
            angular: 1e-9,
            display_chordal: 1e-3,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        },
        reference_size: 1.0,
        minimum_size: 1e-9,
    };
    let replay = PartReplayService::with_policy(policy).unwrap();
    let extrude = TestExtrudeAccess(policy);
    (files, guids, replay, extrude)
}

#[test]
fn body_list_returns_face_keys_and_face_evaluate_succeeds() {
    let (mut files, mut guids, mut replay, extrude) = part_with_4x2x3_cm_block();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_topology(&mut replay);

    let listed: serde_json::Value = wire_call(&host, METHOD_BODY_LIST, &json!({})).unwrap();
    let bodies = listed["bodies"].as_array().expect("bodies array");
    assert_eq!(bodies.len(), 1);
    let face_keys = bodies[0]["faceKeys"]
        .as_array()
        .expect("body.list must include faceKeys");
    assert_eq!(
        face_keys.len(),
        6,
        "extruded block should expose 6 faceKeys"
    );
    let first_key = face_keys[0].as_str().expect("non-empty hex face key");
    assert!(!first_key.is_empty());

    let eval: FaceEvaluateResult = wire_call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        &FaceEvaluateArgs {
            body_index: 0,
            face_key: first_key.to_owned(),
            mode: FACE_EVAL_POINT_AT_PARAM.into(),
            inputs: Some(vec![0.5, 0.5]),
            ..Default::default()
        },
    )
    .expect("body.faceEvaluate must succeed using faceKeys[0] from body.list");
    assert_eq!(eval.points.as_ref().map(Vec::len), Some(3));
}

#[test]
fn surface_world_to_uv_maps_3d_points_on_curved_skin_back_to_uv() {
    let (mut files, mut guids, mut replay, extrude) = setup_surfacing_part();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_topology(&mut replay);

    let s0 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 1.0],
            [4.0, 0.0, 0.8],
            [6.0, 0.0, 0.1],
        ],
        None,
    )
    .unwrap();
    let s1 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 2.5, 0.3],
            [2.0, 2.5, 1.9],
            [4.0, 2.5, 1.5],
            [6.0, 2.5, 0.4],
        ],
        None,
    )
    .unwrap();
    let s2 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 5.0, 0.0],
            [2.0, 5.0, 1.2],
            [4.0, 5.0, 0.9],
            [6.0, 5.0, 0.0],
        ],
        None,
    )
    .unwrap();
    let expected_patch = oblikovati_model::surfacing::primary_surfaces::skin_surface(&[
        s0.clone(),
        s1.clone(),
        s2.clone(),
    ])
    .unwrap();

    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sections": [s0, s1, s2],
                "name": "HoodSkin"
            }))),
        },
    )
    .unwrap();

    // Also verify body.list exposes faceKeys on surface bodies.
    let listed: serde_json::Value = wire_call(&host, METHOD_BODY_LIST, &json!({})).unwrap();
    let face_keys = listed["bodies"][0]["faceKeys"].as_array().unwrap();
    assert_eq!(face_keys.len(), 1);
    let _: FaceEvaluateResult = wire_call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        &FaceEvaluateArgs {
            body_index: 0,
            face_key: face_keys[0].as_str().unwrap().to_owned(),
            mode: FACE_EVAL_POINT_AT_PARAM.into(),
            inputs: Some(vec![0.5, 0.5]),
            ..Default::default()
        },
    )
    .unwrap();

    // Single-point query by feature name.
    let p_target = expected_patch.eval(0.35, 0.72);
    let single: serde_json::Value = wire_call(
        &host,
        METHOD_SURFACE_WORLD_TO_UV,
        &json!({
            "body": "HoodSkin",
            "point": p_target,
        }),
    )
    .unwrap();
    approx(single["u"].as_f64().unwrap(), 0.35, 1e-4);
    approx(single["v"].as_f64().unwrap(), 0.72, 1e-4);
    assert!(single["distance"].as_f64().unwrap() < 1e-4);

    // Batch query by body name ("Srf1").
    let p1 = expected_patch.eval(0.2, 0.4);
    let p2 = expected_patch.eval(0.85, 0.15);
    let batch: serde_json::Value = wire_call(
        &host,
        METHOD_SURFACE_WORLD_TO_UV,
        &json!({
            "body": "Srf1",
            "points": [p1, p2],
        }),
    )
    .unwrap();
    let results = batch["results"].as_array().unwrap();
    assert_eq!(results.len(), 2);
    approx(results[0]["u"].as_f64().unwrap(), 0.2, 1e-4);
    approx(results[0]["v"].as_f64().unwrap(), 0.4, 1e-4);
    approx(results[1]["u"].as_f64().unwrap(), 0.85, 1e-4);
    approx(results[1]["v"].as_f64().unwrap(), 0.15, 1e-4);
}

#[test]
fn surface_continuity_measures_g0_g1_g2_before_and_after_align_surface() {
    let (mut files, mut guids, mut replay, extrude) = setup_surfacing_part();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_topology(&mut replay);

    let make_cubic_skin = |x0: f64, z_tilt: f64| {
        let row = |y: f64| {
            NurbsCurve3D::from_cvs(
                3,
                vec![
                    [x0, y, 0.0],
                    [x0 + 1.0, y, 0.4 + z_tilt],
                    [x0 + 2.0, y, 0.6 + z_tilt * 1.5],
                    [x0 + 3.0, y, 0.2 + z_tilt * 0.5],
                ],
                None,
            )
            .unwrap()
        };
        vec![row(0.0), row(1.5), row(3.0), row(4.5)]
    };

    // Skin1 spans X=[0, 3], Skin2 starts at X=3.4 (discontinuous G0/G1/G2 gap).
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sections": make_cubic_skin(0.0, 0.0),
                "name": "Skin1"
            }))),
        },
    )
    .unwrap();
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sections": make_cubic_skin(3.4, 0.8),
                "name": "Skin2"
            }))),
        },
    )
    .unwrap();

    let before: serde_json::Value = wire_call(
        &host,
        METHOD_SURFACE_CONTINUITY,
        &json!({
            "bodyA": "Skin1",
            "edgeA": "uMax",
            "bodyB": "Skin2",
            "edgeB": "uMin",
            "samples": 17,
        }),
    )
    .unwrap();
    assert_eq!(before["samples"].as_u64(), Some(17));
    assert!(!before["g0"].as_bool().unwrap());
    assert!(before["maxGap"].as_f64().unwrap() > 0.3);

    // Align Skin2's uMin edge to Skin1's uMax edge at G2 curvature continuity.
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "alignSurface".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["Skin1", "Skin2"],
                "masterEdge": "uMax",
                "slaveEdge": "uMin",
                "continuity": "g2Curvature",
                "name": "Align1"
            }))),
        },
    )
    .unwrap();

    let after: serde_json::Value = wire_call(
        &host,
        METHOD_SURFACE_CONTINUITY,
        &json!({
            "bodyA": "Skin1",
            "edgeA": "uMax",
            "bodyB": "Skin2",
            "edgeB": "uMin",
            "samples": 17,
        }),
    )
    .unwrap();
    assert!(
        after["g0"].as_bool().unwrap(),
        "expected G0 after alignSurface, got {after}"
    );
    assert!(
        after["g1"].as_bool().unwrap(),
        "expected G1 after alignSurface, got {after}"
    );
    assert!(
        after["g2"].as_bool().unwrap(),
        "expected G2 after alignSurface, got {after}"
    );
    assert!(after["maxGap"].as_f64().unwrap() < 1e-3);
    assert!(after["maxAngleDeg"].as_f64().unwrap() < 0.1);
    assert!(after["maxCurvatureDiff"].as_f64().unwrap() < 0.1);
}

#[test]
fn b1_b2_b3_b4_mismatched_span_align_g1_g2_and_unit_parity() {
    let (mut files, mut guids, mut replay, extrude) = setup_surfacing_part();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_topology(&mut replay);

    let make_sections = |xs: &[f64], y0: f64, y_dir: f64, z_scale: f64| -> Vec<NurbsCurve3D> {
        xs.iter()
            .map(|&x| {
                let zb = 280.0 + (1150.0 - x) * 0.52;
                NurbsCurve3D::from_cvs(
                    3,
                    vec![
                        [x, y0, zb],
                        [x, y0 + y_dir * 40.0, zb + 12.0 * z_scale],
                        [x, y0 + y_dir * 90.0, zb + 18.0 * z_scale],
                        [x, y0 + y_dir * 150.0, zb + 5.0 * z_scale],
                    ],
                    None,
                )
                .unwrap()
            })
            .collect()
    };

    let xs_hood = [1200.0, 1150.0, 1080.0, 1000.0, 920.0, 840.0, 780.0, 720.0];
    let xs_fender = [1150.0, 1080.0, 1000.0, 920.0, 840.0, 780.0, 720.0];

    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sections": make_sections(&xs_hood, 436.0, -1.0, 1.0),
                "name": "Skin1"
            }))),
        },
    )
    .unwrap();
    let _: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "sections": make_sections(&xs_fender, 442.5, 1.0, 2.2),
                "name": "Skin2"
            }))),
        },
    )
    .unwrap();

    let cont_before: serde_json::Value = wire_call(
        &host,
        METHOD_SURFACE_CONTINUITY,
        &json!({
            "bodyA": "Skin1", "edgeA": "uMin",
            "bodyB": "Skin2", "edgeB": "uMin",
            "samples": 17,
        }),
    )
    .unwrap();
    let gap_before_cont = cont_before["maxGap"].as_f64().unwrap();

    let align_g1_resp: serde_json::Value = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "alignSurface".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["Skin1", "Skin2"],
                "masterEdge": "uMin",
                "slaveEdge": "uMin",
                "continuity": "g1Tangent",
                "name": "Align1"
            }))),
        },
    )
    .unwrap();
    let rep_g1 = align_g1_resp.get("alignReport").expect("alignReport G1");
    let gap_before_rep = rep_g1["gapBefore"].as_f64().unwrap();
    let gap_after_rep = rep_g1["gapAfter"].as_f64().unwrap();
    let angle_after_rep = rep_g1["angleAfterDeg"].as_f64().unwrap();

    // B1: surface.continuity maxGap and alignReport.gapBefore must agree (no 10x mismatch).
    approx(gap_before_cont, gap_before_rep, 1e-4);
    assert!(gap_after_rep < 0.05, "B2: gapAfter={gap_after_rep}");
    assert!(angle_after_rep < 0.1, "B2: angleAfterDeg={angle_after_rep}");

    let cont_g1: serde_json::Value = wire_call(
        &host,
        METHOD_SURFACE_CONTINUITY,
        &json!({
            "bodyA": "Skin1", "edgeA": "uMin",
            "bodyB": "Skin2", "edgeB": "uMin",
            "samples": 17,
        }),
    )
    .unwrap();
    approx(cont_g1["maxGap"].as_f64().unwrap(), gap_after_rep, 1e-4);
    assert!(cont_g1["g0"].as_bool().unwrap(), "B2 G0: {cont_g1}");
    assert!(cont_g1["g1"].as_bool().unwrap(), "B2 G1: {cont_g1}");
    let curv_after_g1 = cont_g1["maxCurvatureDiff"].as_f64().unwrap();

    // B3: chained alignSurface G2 targeting Skin2 must NOT be a no-op and must achieve G2.
    let _: serde_json::Value = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "alignSurface".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["Skin1", "Skin2"],
                "masterEdge": "uMin",
                "slaveEdge": "uMin",
                "continuity": "g2Curvature",
                "name": "Align2"
            }))),
        },
    )
    .unwrap();

    let cont_g2: serde_json::Value = wire_call(
        &host,
        METHOD_SURFACE_CONTINUITY,
        &json!({
            "bodyA": "Skin1", "edgeA": "uMin",
            "bodyB": "Skin2", "edgeB": "uMin",
            "samples": 17,
        }),
    )
    .unwrap();
    assert!(cont_g2["g0"].as_bool().unwrap(), "B3 G0: {cont_g2}");
    assert!(cont_g2["g1"].as_bool().unwrap(), "B3 G1: {cont_g2}");
    assert!(cont_g2["g2"].as_bool().unwrap(), "B3 G2: {cont_g2}");
    let curv_after_g2 = cont_g2["maxCurvatureDiff"].as_f64().unwrap();
    assert!(
        curv_after_g2 < curv_after_g1,
        "B3: expected G2 curvature diff ({curv_after_g2}) < G1 ({curv_after_g1})"
    );
}

#[test]
fn b5_body_face_evaluate_supports_face_index_default_mode_and_point_output() {
    let (mut files, mut guids, mut replay, extrude) = part_with_4x2x3_cm_block();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_topology(&mut replay);

    // 1. faceIndex + omitted mode + omitted inputs -> defaults to pointAtParam at midpoint.
    let mid: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        &json!({ "bodyIndex": 0, "faceIndex": 0 }),
    )
    .expect("body.faceEvaluate with faceIndex and default mode");
    let mid_pt = mid["point"].as_array().expect("top-level point [x,y,z]");
    assert_eq!(mid_pt.len(), 3);
    assert!(
        mid_pt
            .iter()
            .all(|v| v.as_f64().is_some_and(f64::is_finite))
    );
    assert_eq!(mid["points"].as_array().map(Vec::len), Some(3));
    assert_eq!(mid["paramRange"].as_array().map(Vec::len), Some(4));

    // 2. Explicit mode = "pointAtParam" with u/v shorthand returns point + points.
    let uv_eval: serde_json::Value = wire_call(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        &json!({
            "bodyIndex": 0,
            "faceIndex": 0,
            "mode": "pointAtParam",
            "u": 0.5,
            "v": 0.5,
        }),
    )
    .expect("body.faceEvaluate pointAtParam with u/v");
    let pt = uv_eval["point"].as_array().expect("point array");
    let pts = uv_eval["points"].as_array().expect("points array");
    assert_eq!(pt.len(), 3);
    assert_eq!(pts.len(), 3);
    for i in 0..3 {
        approx(pt[i].as_f64().unwrap(), pts[i].as_f64().unwrap(), 1e-12);
    }

    // 3. Out-of-range faceIndex returns an error.
    let err = wire_call::<_, serde_json::Value>(
        &host,
        METHOD_BODY_FACE_EVALUATE,
        &json!({ "bodyIndex": 0, "faceIndex": 99 }),
    )
    .expect_err("out-of-range faceIndex must error");
    assert!(err.0.contains("faceIndex 99"), "unexpected error: {err:?}");
}
