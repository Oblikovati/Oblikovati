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
    assert_eq!(face_keys.len(), 6, "extruded block should expose 6 faceKeys");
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
    let expected_patch =
        oblikovati_model::surfacing::primary_surfaces::skin_surface(&[s0.clone(), s1.clone(), s2.clone()])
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
    assert!(before["maxGap"].as_f64().unwrap() > 1.0);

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
