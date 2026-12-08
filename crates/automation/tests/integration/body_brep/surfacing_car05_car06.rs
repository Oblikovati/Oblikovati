// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation `features.add` tests for CAR-05 (`surfaceFillet` via `bodyRefs`
//! with auto normal orientation on mirrored +Y / -Y corners) and CAR-06 (first-class
//! `curve3d` / `cvCurve` / `editPointCurve` / `sectionCurve` features consumed by `skin`).

use super::*;
use oblikovati_api::wire::{
    AddFeatureArgs, FeatureInfo, ListFeatureKindsResult, METHOD_FEATURES_ADD, METHOD_FEATURES_LIST,
};
use oblikovati_model::surfacing::NurbsCurve3D;

fn setup_empty_part() -> (TestFiles, TestGuids, PartReplayService, TestExtrudeAccess) {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(0);
    let contents = format!("schemaVersion: 2\ndocumentType: {}\n", DOCUMENT_PART.0);
    let package = DocumentPackage::decode(contents.as_bytes()).unwrap();
    let _ = files
        .create(
            Path::new("/fixtures/car05_car06.obk"),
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
fn car05_surface_fillet_body_refs_works_on_pos_and_neg_y_mirrored_skinned_bodies() {
    let (mut files, mut guids, mut replay, extrude) = setup_empty_part();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_update(&mut replay);

    let add_skin = |name: &str, s0: NurbsCurve3D, s1: NurbsCurve3D| {
        let _: FeatureInfo = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "skin".into(),
                args: JsonValue(Some(json!({
                    "sections": [s0, s1],
                    "name": name
                }))),
            },
        )
        .unwrap_or_else(|e| panic!("add skin {name}: {e}"));
    };

    // +Y side corner
    add_skin(
        "RoofPos",
        NurbsCurve3D::line([0.0, 0.0, 4.0], [10.0, 0.0, 4.0]),
        NurbsCurve3D::line([0.0, 4.0, 4.0], [10.0, 4.0, 4.0]),
    );
    add_skin(
        "SidePos",
        NurbsCurve3D::line([0.0, 4.0, 0.0], [10.0, 4.0, 0.0]),
        NurbsCurve3D::line([0.0, 4.0, 4.0], [10.0, 4.0, 4.0]),
    );

    // -Y mirrored side corner
    add_skin(
        "RoofNeg",
        NurbsCurve3D::line([0.0, 0.0, 4.0], [10.0, 0.0, 4.0]),
        NurbsCurve3D::line([0.0, -4.0, 4.0], [10.0, -4.0, 4.0]),
    );
    add_skin(
        "SideNeg",
        NurbsCurve3D::line([0.0, -4.0, 0.0], [10.0, -4.0, 0.0]),
        NurbsCurve3D::line([0.0, -4.0, 4.0], [10.0, -4.0, 4.0]),
    );

    // Fillet +Y corner by plain string bodyRefs with NO manual flip flags
    let f_pos: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfaceFillet".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["RoofPos", "SidePos"],
                "radius": 0.75,
                "name": "FilletPos"
            }))),
        },
    )
    .expect("CAR-05 +Y fillet by bodyRefs without manual flip flags");
    assert_eq!(f_pos.name, "FilletPos");

    // Fillet -Y mirrored corner by plain string bodyRefs with NO manual flip flags
    let f_neg: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "surfaceFillet".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["RoofNeg", "SideNeg"],
                "radius": 0.75,
                "name": "FilletNeg"
            }))),
        },
    )
    .expect("CAR-05 -Y mirrored fillet by bodyRefs without manual flip flags");
    assert_eq!(f_neg.name, "FilletNeg");

    // Explicit flip flags are still honored: at least one explicit (fa, fb) fails as non-meeting.
    let mut rejected = 0usize;
    for (fa, fb) in [(false, false), (true, true), (true, false), (false, true)] {
        let res: Result<FeatureInfo, _> = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "surfaceFillet".into(),
                args: JsonValue(Some(json!({
                    "bodyRefs": ["RoofNeg", "SideNeg"],
                    "radius": 0.75,
                    "flipNormalA": fa,
                    "flipNormalB": fb
                }))),
            },
        );
        if res.is_err() {
            rejected += 1;
        }
    }
    assert!(
        rejected >= 1,
        "explicit flipNormalA/flipNormalB must be honored and reject non-meeting orientations"
    );
}

#[test]
fn car06_curve3d_cv_edit_point_section_features_consumed_by_skin() {
    let (mut files, mut guids, mut replay, extrude) = setup_empty_part();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_update(&mut replay);

    let kinds: ListFeatureKindsResult =
        wire_call(&host, METHOD_FEATURES_LIST, &json!({})).expect("features.list");
    let registered: Vec<String> = kinds
        .kinds
        .unwrap_or_default()
        .into_iter()
        .map(|k| k.kind)
        .collect();
    for expected in ["curve3d", "cvCurve", "editPointCurve", "sectionCurve"] {
        assert!(
            registered.iter().any(|k| k == expected),
            "features.list missing {expected:?}"
        );
    }

    // 1. CV Curve3D feature via `curve3d` (mode: "cv")
    let cv_feat: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "curve3d".into(),
            args: JsonValue(Some(json!({
                "mode": "cv",
                "degree": 3,
                "controlPoints": [
                    [0.0, 0.0, 0.0],
                    [2.0, 0.0, 1.5],
                    [4.0, 0.0, 1.5],
                    [6.0, 0.0, 0.0]
                ],
                "name": "CurveCV"
            }))),
        },
    )
    .expect("create CV Curve3D");
    assert_eq!(cv_feat.name, "CurveCV");

    // 2. Point-interpolated (Edit Point) Curve3D feature via `editPointCurve`
    let ep_feat: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "editPointCurve".into(),
            args: JsonValue(Some(json!({
                "degree": 3,
                "points": [
                    [0.0, 4.0, 0.2],
                    [2.0, 4.0, 1.8],
                    [4.0, 4.0, 1.4],
                    [6.0, 4.0, 0.4]
                ],
                "name": "CurveEditPt"
            }))),
        },
    )
    .expect("create EditPoint Curve3D");
    assert_eq!(ep_feat.name, "CurveEditPt");

    // 3. Initial Skin consuming the two Curve3D features by name via `curveRefs`
    let guide_skin: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "curveRefs": ["CurveCV", "CurveEditPt"],
                "name": "GuideSkin"
            }))),
        },
    )
    .expect("create GuideSkin from Curve3D refs");
    assert_eq!(guide_skin.name, "GuideSkin");

    // 4. Section Curve3D intersecting GuideSkin with plane Y = 2.0
    let sec_feat: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "sectionCurve".into(),
            args: JsonValue(Some(json!({
                "bodyRefs": ["GuideSkin"],
                "planeOrigin": [0.0, 2.0, 0.0],
                "planeNormal": [0.0, 1.0, 0.0],
                "degree": 3,
                "name": "MidSection"
            }))),
        },
    )
    .expect("create Section Curve3D");
    assert_eq!(sec_feat.name, "MidSection");

    // 5. Final Skin consuming CV + Section + EditPoint Curve3D features by name
    let final_skin: FeatureInfo = wire_call(
        &host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue(Some(json!({
                "curveRefs": ["CurveCV", "MidSection", "CurveEditPt"],
                "name": "FinalSkin"
            }))),
        },
    )
    .expect("create FinalSkin from CV + Section + EditPoint Curve3D refs");
    assert_eq!(final_skin.name, "FinalSkin");
}
