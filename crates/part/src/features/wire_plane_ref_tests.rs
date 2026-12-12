// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests verifying uniform origin and custom work-plane acceptance in Draft and Split (#4347).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        draft::DraftPartingTool,
        hole::HoleOriginPlane,
        part::PartFeatureDefinition,
        split::SplitTool,
        work_plane::{WorkPlaneDistance, WorkPlaneReference},
    },
    features::{draft, split},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane, WorkPlaneOrigin};
use serde_json::json;

fn sample_doc_with_box_and_plane() -> (
    PartDocument,
    PartEvaluationService,
    FeatureId,
    String,
    String,
) {
    let mut doc = PartDocument::new(DocumentId::new(911).unwrap(), "WorkPlaneUniformity");
    let mut sk = Sketch2D::default();
    let p0 = SketchEntityId(1);
    let p1 = SketchEntityId(2);
    let p2 = SketchEntityId(3);
    let p3 = SketchEntityId(4);
    sk.add_point(p0, [0.0, 0.0]).unwrap();
    sk.add_point(p1, [4.0, 0.0]).unwrap();
    sk.add_point(p2, [4.0, 4.0]).unwrap();
    sk.add_point(p3, [0.0, 4.0]).unwrap();
    sk.add_line(SketchEntityId(5), [p0, p1]).unwrap();
    sk.add_line(SketchEntityId(6), [p1, p2]).unwrap();
    sk.add_line(SketchEntityId(7), [p2, p3]).unwrap();
    sk.add_line(SketchEntityId(8), [p3, p0]).unwrap();
    let sk_id = doc.add_sketch("BaseSketch", SketchPlane::xy(), sk).unwrap();
    let mut eval = PartEvaluationService::new();
    let policy = crate::eval::default_part_policy();
    let profiles = doc.discover_sketch_profiles(sk_id, policy).unwrap();
    let extrude =
        PartFeatureDefinition::extrude_new_body(sk_id, profiles[0].selection(), 4.0, 0.0).unwrap();
    doc.append_feature("BaseBox", extrude).unwrap();
    let plane_id = doc
        .append_feature(
            "MidPlane",
            PartFeatureDefinition::Offset {
                base: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
                distance: WorkPlaneDistance::Constant(2.0),
            },
        )
        .unwrap();
    let evaluated = eval.evaluate(&mut doc).unwrap();
    let solid = evaluated
        .evaluation()
        .ordered_body_slots()
        .next()
        .unwrap()
        .1;
    let mut face_keys = solid
        .face_reference_keys(evaluated.scope(), evaluated.document_guid())
        .unwrap()
        .into_iter();
    let pull_face = STANDARD.encode(face_keys.next().unwrap());
    let draft_face = STANDARD.encode(face_keys.next().unwrap());
    (doc, eval, plane_id, pull_face, draft_face)
}

#[test]
fn draft_accepts_origin_and_custom_work_planes_and_rejects_unknown() {
    let (mut doc, mut eval, plane_id, pull_b64, face_b64) = sample_doc_with_box_and_plane();
    for parting in [
        json!(format!("plane/{}", plane_id.0)),
        json!("MidPlane"),
        json!(0),
    ] {
        let (_, def) = draft::wire_add(
            &mut doc,
            &mut eval,
            &json!({
                "faceKeys": [face_b64],
                "pullFaceKey": pull_b64,
                "mode": "partingTool",
                "partingPlane": parting,
                "angleDeg": 3.0
            }),
        )
        .unwrap_or_else(|e| panic!("draft with partingPlane={parting}: {e}"));
        let PartFeatureDefinition::Draft(d) = def else {
            panic!("expected Draft");
        };
        assert_eq!(
            d.recipe().parting_tool,
            Some(DraftPartingTool::WorkPlane(plane_id))
        );
    }

    let (_, orig_def) = draft::wire_add(
        &mut doc,
        &mut eval,
        &json!({
            "faceKeys": [face_b64],
            "pullFaceKey": pull_b64,
            "mode": "partingTool",
            "partingPlane": "origin/plane/xy",
            "angleDeg": 3.0
        }),
    )
    .expect("draft with origin/plane/xy");
    let PartFeatureDefinition::Draft(d_orig) = orig_def else {
        panic!("expected Draft");
    };
    assert_eq!(
        d_orig.recipe().parting_tool,
        Some(DraftPartingTool::OriginPlane(HoleOriginPlane::Xy))
    );

    let err = draft::wire_add(
        &mut doc,
        &mut eval,
        &json!({
            "faceKeys": [face_b64],
            "pullFaceKey": pull_b64,
            "mode": "partingTool",
            "partingPlane": "NoSuchPlane",
            "angleDeg": 3.0
        }),
    )
    .expect_err("unknown work plane must fail");
    assert!(err.to_string().contains("NoSuchPlane"), "{err}");
}

#[test]
fn split_accepts_origin_and_custom_work_planes_and_rejects_unknown() {
    let (mut doc, mut eval, plane_id, _, _) = sample_doc_with_box_and_plane();
    for payload in [
        json!({ "plane": format!("plane/{}", plane_id.0) }),
        json!({ "plane": "MidPlane" }),
        json!({ "plane": 0 }),
        json!({ "workPlane": plane_id.0 }),
    ] {
        let (_, def) = split::wire_add(&mut doc, &mut eval, &payload, true)
            .unwrap_or_else(|e| panic!("split with {payload}: {e}"));
        let PartFeatureDefinition::Split(s) = def else {
            panic!("expected Split");
        };
        assert_eq!(s.recipe().tool, SplitTool::WorkPlane(plane_id));
    }

    let (_, orig_def) = split::wire_add(
        &mut doc,
        &mut eval,
        &json!({ "plane": "origin/plane/xz" }),
        true,
    )
    .expect("split with origin/plane/xz");
    let PartFeatureDefinition::Split(s_orig) = orig_def else {
        panic!("expected Split");
    };
    assert_eq!(
        s_orig.recipe().tool,
        SplitTool::OriginPlane(HoleOriginPlane::Xz)
    );

    let err = split::wire_add(
        &mut doc,
        &mut eval,
        &json!({ "plane": "MissingPlane" }),
        true,
    )
    .expect_err("unknown split plane must fail");
    assert!(err.to_string().contains("MissingPlane"), "{err}");

    let err_id = split::wire_add(&mut doc, &mut eval, &json!({ "workPlane": 999 }), true)
        .expect_err("unknown workPlane id must fail");
    assert!(err_id.to_string().contains("999"), "{err_id}");
}

#[test]
fn surfacing_symmetry_accepts_origin_and_custom_work_planes_and_rejects_unknown() {
    let (mut doc, mut eval, plane_id, _, _) = sample_doc_with_box_and_plane();
    for plane_ref in [
        format!("plane/{}", plane_id.0),
        "MidPlane".into(),
        "0".into(),
        "origin/plane/xz".into(),
        "XY".into(),
    ] {
        let req = json!({
            "enabled": true,
            "workPlaneRef": plane_ref,
            "centerlineContinuity": "g1"
        })
        .to_string();
        let res = crate::features::wire_surfacing::try_dispatch_surfacing(
            &mut doc,
            &mut eval,
            oblikovati_api::wire::METHOD_SYMMETRY_SET,
            &req,
        )
        .expect("method dispatched")
        .unwrap_or_else(|e| panic!("symmetry.set with {plane_ref:?} failed: {e}"));
        let parsed: serde_json::Value = serde_json::from_str(&res).unwrap();
        assert_eq!(parsed["enabled"], true);
    }

    let realize_req = json!({ "workPlaneRef": "MidPlane", "stitch": false }).to_string();
    let realized = crate::features::wire_surfacing::try_dispatch_surfacing(
        &mut doc,
        &mut eval,
        oblikovati_api::wire::METHOD_SYMMETRY_REALIZE,
        &realize_req,
    )
    .expect("method dispatched")
    .expect("symmetry.realize on custom work plane name must succeed");
    let parsed: serde_json::Value = serde_json::from_str(&realized).unwrap();
    assert!(
        !parsed["outputs"]["bodyKey"]
            .as_str()
            .unwrap_or("")
            .is_empty()
    );

    let bad_req = json!({ "enabled": true, "workPlaneRef": "MissingSymPlane" }).to_string();
    let err = crate::features::wire_surfacing::try_dispatch_surfacing(
        &mut doc,
        &mut eval,
        oblikovati_api::wire::METHOD_SYMMETRY_SET,
        &bad_req,
    )
    .expect("method dispatched")
    .expect_err("unknown symmetry work plane must fail");
    assert!(err.to_string().contains("MissingSymPlane"), "{err}");
}
