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
    let (mut doc, mut eval, plane_id, _, face_b64) = sample_doc_with_box_and_plane();
    for neutral in [
        format!("plane/{}", plane_id.0),
        "MidPlane".into(),
        "3".into(),
    ] {
        let dto = oblikovati_api::wire::featureargs::Draft {
            face_refs: Some(vec![face_b64.clone()]),
            angle: "3 deg".into(),
            neutral_plane: neutral.clone(),
            ..Default::default()
        };
        let (_, def) = draft::wire_add(&mut doc, &mut eval, &serde_json::to_value(dto).unwrap())
            .unwrap_or_else(|e| panic!("draft with neutralPlane={neutral}: {e}"));
        let PartFeatureDefinition::Draft(d) = def else {
            panic!("expected Draft");
        };
        assert_eq!(
            d.recipe().parting_tool,
            Some(DraftPartingTool::WorkPlane(plane_id))
        );
    }

    let orig_dto = oblikovati_api::wire::featureargs::Draft {
        face_refs: Some(vec![face_b64.clone()]),
        angle: "3 deg".into(),
        neutral_plane: "origin/plane/xy".into(),
        ..Default::default()
    };
    let (_, orig_def) = draft::wire_add(
        &mut doc,
        &mut eval,
        &serde_json::to_value(orig_dto).unwrap(),
    )
    .expect("draft with origin/plane/xy");
    let PartFeatureDefinition::Draft(d_orig) = orig_def else {
        panic!("expected Draft");
    };
    assert_eq!(
        d_orig.recipe().parting_tool,
        Some(DraftPartingTool::OriginPlane(HoleOriginPlane::Xy))
    );

    let bad_dto = oblikovati_api::wire::featureargs::Draft {
        face_refs: Some(vec![face_b64]),
        angle: "3 deg".into(),
        neutral_plane: "NoSuchPlane".into(),
        ..Default::default()
    };
    let err = draft::wire_add(&mut doc, &mut eval, &serde_json::to_value(bad_dto).unwrap())
        .expect_err("unknown work plane must fail");
    assert!(err.to_string().contains("NoSuchPlane"), "{err}");
}

#[test]
fn split_accepts_origin_and_custom_work_planes_and_rejects_unknown() {
    let (mut doc, mut eval, plane_id, _, _) = sample_doc_with_box_and_plane();
    for (wp_idx, expected) in [
        (2, SplitTool::OriginPlane(HoleOriginPlane::Xy)),
        (3, SplitTool::WorkPlane(plane_id)),
    ] {
        let dto = oblikovati_api::wire::featureargs::SplitSolid {
            work_plane_index: wp_idx,
            keep: "both".into(),
            type_: "splitSolid".into(),
            ..Default::default()
        };
        let payload = serde_json::to_value(dto).unwrap();
        let (_, def) = split::wire_add_solid(&mut doc, &mut eval, &payload)
            .unwrap_or_else(|e| panic!("split with {payload}: {e}"));
        let PartFeatureDefinition::Split(s) = def else {
            panic!("expected Split");
        };
        assert_eq!(s.recipe().tool, expected);
    }

    let bad_id = oblikovati_api::wire::featureargs::SplitSolid {
        work_plane_index: 999,
        ..Default::default()
    };
    let err_id = split::wire_add_solid(&mut doc, &mut eval, &serde_json::to_value(bad_id).unwrap())
        .expect_err("unknown workPlaneIndex must fail");
    assert!(err_id.to_string().contains("999"), "{err_id}");

    let neg = oblikovati_api::wire::featureargs::SplitSolid {
        work_plane_index: -1,
        ..Default::default()
    };
    assert!(
        split::wire_add_solid(&mut doc, &mut eval, &serde_json::to_value(neg).unwrap()).is_err()
    );
}

#[test]
fn surfacing_symmetry_accepts_origin_and_custom_work_planes_and_rejects_unknown() {
    let (mut doc, mut eval, plane_id, _, _) = sample_doc_with_box_and_plane();
    for plane_ref in [
        format!("plane/{}", plane_id.0),
        "MidPlane".into(),
        "3".into(),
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

    // The view would draw the mirrored half over the real one (#4405).
    let after = doc.symmetry_state();
    assert!(
        !after.enabled && !after.work_plane_ref.is_empty(),
        "{after:?}"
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

fn solid_volume(doc: &mut PartDocument, eval: &mut PartEvaluationService) -> f64 {
    let ev = eval.evaluate(doc).expect("evaluate drafted solid");
    ev.body_mass_integrals(0, 0.0)
        .expect("solid properties")
        .geometry
        .volume
}

#[test]
fn draft_pull_direction_flips_direction_and_changes_evaluated_volume() {
    let (mut doc_pos, mut eval_pos, _, _, _) = sample_doc_with_box_and_plane();
    let (mut doc_neg, mut eval_neg, _, _, _) = sample_doc_with_box_and_plane();
    let side_geom = oblikovati_api::wire::featureargs::GeomFaceSel {
        centroid: Some(vec![4.0, 2.0, 2.0]),
        normal: Some(vec![1.0, 0.0, 0.0]),
    };
    let dto_pos = oblikovati_api::wire::featureargs::Draft {
        faces_geom: Some(vec![side_geom.clone()]),
        angle: "10 deg".into(),
        neutral_plane: "origin/plane/xy".into(),
        pull_direction: Some(vec![0.0, 0.0, 1.0]),
        ..Default::default()
    };
    let dto_neg = oblikovati_api::wire::featureargs::Draft {
        faces_geom: Some(vec![side_geom]),
        angle: "10 deg".into(),
        neutral_plane: "origin/plane/xy".into(),
        pull_direction: Some(vec![0.0, 0.0, -1.0]),
        ..Default::default()
    };
    let (_, def_pos) = draft::wire_add(
        &mut doc_pos,
        &mut eval_pos,
        &serde_json::to_value(dto_pos).unwrap(),
    )
    .expect("draft +Z pullDirection with facesGeom");
    let (_, def_neg) = draft::wire_add(
        &mut doc_neg,
        &mut eval_neg,
        &serde_json::to_value(dto_neg).unwrap(),
    )
    .expect("draft -Z pullDirection with facesGeom");
    let PartFeatureDefinition::Draft(dp) = &def_pos else {
        panic!("expected Draft");
    };
    let PartFeatureDefinition::Draft(dn) = &def_neg else {
        panic!("expected Draft");
    };
    assert!(!dp.recipe().direction_flipped);
    assert!(dn.recipe().direction_flipped);
    doc_pos.append_feature("DraftPos", def_pos).unwrap();
    doc_neg.append_feature("DraftNeg", def_neg).unwrap();
    let vol_pos = solid_volume(&mut doc_pos, &mut eval_pos);
    let vol_neg = solid_volume(&mut doc_neg, &mut eval_neg);
    assert!(
        (vol_pos - vol_neg).abs() > 1.0,
        "opposite pullDirection vectors must produce distinct drafted volumes: +Z={vol_pos}, -Z={vol_neg}"
    );
}

#[test]
fn draft_pull_direction_without_neutral_plane_and_unmatched_faces_geom() {
    let (mut doc, mut eval, _, _, _) = sample_doc_with_box_and_plane();
    let side_geom = oblikovati_api::wire::featureargs::GeomFaceSel {
        centroid: Some(vec![4.0, 2.0, 2.0]),
        normal: Some(vec![1.0, 0.0, 0.0]),
    };
    let dto_up = oblikovati_api::wire::featureargs::Draft {
        faces_geom: Some(vec![side_geom.clone()]),
        angle: "6 deg".into(),
        pull_direction: Some(vec![0.0, 0.0, 1.0]),
        ..Default::default()
    };
    let dto_down = oblikovati_api::wire::featureargs::Draft {
        faces_geom: Some(vec![side_geom]),
        angle: "6 deg".into(),
        pull_direction: Some(vec![0.0, 0.0, -1.0]),
        ..Default::default()
    };
    let (_, def_up) = draft::wire_add(&mut doc, &mut eval, &serde_json::to_value(dto_up).unwrap())
        .expect("draft +Z pullDirection without neutralPlane");
    let (_, def_down) = draft::wire_add(
        &mut doc,
        &mut eval,
        &serde_json::to_value(dto_down).unwrap(),
    )
    .expect("draft -Z pullDirection without neutralPlane");
    let (PartFeatureDefinition::Draft(du), PartFeatureDefinition::Draft(dd)) = (def_up, def_down)
    else {
        panic!("expected Draft");
    };
    assert_ne!(
        du.recipe().pull_direction,
        dd.recipe().pull_direction,
        "pullDirection +Z vs -Z must resolve distinct opposite planar faces"
    );

    let bad_geom = oblikovati_api::wire::featureargs::Draft {
        faces_geom: Some(vec![oblikovati_api::wire::featureargs::GeomFaceSel {
            centroid: Some(vec![99.0, 99.0, 99.0]),
            normal: Some(vec![1.0, 0.0, 0.0]),
        }]),
        angle: "5 deg".into(),
        neutral_plane: "origin/plane/xy".into(),
        ..Default::default()
    };
    let err = draft::wire_add(
        &mut doc,
        &mut eval,
        &serde_json::to_value(bad_geom).unwrap(),
    )
    .expect_err("unmatched facesGeom must return DomainError");
    assert!(err.to_string().contains("facesGeom[0]"), "{err}");
}

#[test]
fn extrude_wire_add_uses_typed_dto_and_rejects_malformed_direction() {
    let (mut doc, mut eval, _, _, _) = sample_doc_with_box_and_plane();
    let dto = oblikovati_api::wire::featureargs::Extrude {
        sketch_index: 0,
        profile_index: 0,
        distance: "2 cm".into(),
        operation: "new".into(),
        direction: "symmetric".into(),
        taper: "3 deg".into(),
        ..Default::default()
    };
    let (_, def) = crate::features::extrude::wire_add(
        &mut doc,
        &mut eval,
        &serde_json::to_value(dto).unwrap(),
    )
    .expect("canonical featureargs::Extrude must succeed");
    assert!(matches!(def, PartFeatureDefinition::SketchPrism(_)));

    let bad = json!({ "sketchIndex": 0, "distance": "2 cm", "direction": 123 });
    assert!(crate::features::extrude::wire_add(&mut doc, &mut eval, &bad).is_err());
}

#[test]
fn sculpt_edit_rejects_invalid_direction_and_invalid_scalar_side_code() {
    let (mut doc, mut eval, _, _, _) = sample_doc_with_box_and_plane();
    let evaluated = eval.evaluate(&mut doc).unwrap();
    let body_key = evaluated
        .evaluation()
        .ordered_bodies()
        .next()
        .unwrap()
        .body_reference_key(evaluated.scope(), evaluated.document_guid())
        .unwrap()
        .to_vec();
    let def = PartFeatureDefinition::Sculpt(Box::new(
        crate::feature::sculpt::SculptDefinition::from_recipe(
            crate::feature::sculpt::SculptRecipe {
                version: 1,
                operation: crate::feature::sculpt::SculptOperation::NewSolid,
                surfaces: vec![crate::feature::sculpt::SculptSurfaceSelection {
                    body: body_key,
                    side: crate::feature::sculpt::SculptSurfaceSide::Direction1,
                }],
                target_solid: None,
            },
        )
        .unwrap(),
    ));
    let bad_scalar = oblikovati_api::wire::EditFeatureArgs {
        id: 1,
        scalars: Some(vec![oblikovati_api::wire::ScalarEdit {
            index: 0,
            value: "9".into(),
        }]),
        ..Default::default()
    };
    assert!(
        (crate::features::sculpt::SPEC.apply_edit)(&mut doc, &mut eval, &def, &bad_scalar).is_err()
    );
    let bad_dir = oblikovati_api::wire::EditFeatureArgs {
        id: 1,
        args: oblikovati_api::json::JsonValue(Some(
            serde_json::to_value(oblikovati_api::wire::featureargs::Sculpt {
                surfaces: Some(vec![oblikovati_api::wire::featureargs::SculptSurface {
                    body_index: 0,
                    direction: "sideways".into(),
                }]),
                ..Default::default()
            })
            .unwrap(),
        )),
        ..Default::default()
    };
    assert!(
        (crate::features::sculpt::SPEC.apply_edit)(&mut doc, &mut eval, &def, &bad_dir).is_err()
    );
}
