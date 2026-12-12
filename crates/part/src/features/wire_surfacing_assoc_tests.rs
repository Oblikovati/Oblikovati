// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests proving associative curve edit recomputation (`blendCurve`, `rebuildCurve`,
//! `fairCurve`, `planarizeCurve`) when upstream parent curves change (#4250, #4254).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId, FeatureReadKey,
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfacingFeatureDefinition, SurfacingFeatureRecipe, SurfacingOperation,
        },
    },
    features::{
        wire_surfacing_align::wire_add_surfacing_align,
        wire_surfacing_curves::wire_add_surfacing_curve,
        wire_surfacing_mesh::wire_add_surfacing_mesh,
        wire_surfacing_primary::wire_add_surfacing_primary,
        wire_surfacing_subd::wire_add_surfacing_subd,
    },
    kernel::body_queries::hex_key,
    surfacing::NurbsCurve3D,
};
use oblikovati_api::wire::featureargs::{
    BlendCurve, CvCurve, KIND_BLEND_CURVE, KIND_CV_CURVE, SurfacingEntityRef,
};
use oblikovati_foundation::DocumentId;
use serde_json::json;

fn add_cv_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    name: &str,
    pts: Vec<[f64; 3]>,
) -> (FeatureId, String) {
    let dto = CvCurve {
        degree: 3,
        points: Some(pts.into_iter().map(|p| Some(p.to_vec())).collect()),
        ..Default::default()
    };
    let mut payload = serde_json::to_value(&dto).unwrap();
    payload["name"] = json!(name);
    let (fname, def) = wire_add_surfacing_curve(doc, eval, KIND_CV_CURVE, &payload).unwrap();
    let fid = doc.append_feature(&fname, def).unwrap();
    let evaluated = eval.evaluate(doc).unwrap();
    let (_, solid) = evaluated
        .evaluation()
        .ordered_body_slots()
        .find(|((slot_fid, _), _)| *slot_fid == fid)
        .unwrap();
    let key = hex_key(
        solid
            .body_reference_key(evaluated.scope(), evaluated.document_guid())
            .unwrap(),
    );
    (fid, key)
}

fn replace_cv_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    fid: FeatureId,
    pts: Vec<[f64; 3]>,
) {
    let dto = CvCurve {
        degree: 3,
        points: Some(pts.into_iter().map(|p| Some(p.to_vec())).collect()),
        ..Default::default()
    };
    let payload = serde_json::to_value(&dto).unwrap();
    let (_, new_def) = wire_add_surfacing_curve(doc, eval, KIND_CV_CURVE, &payload).unwrap();
    doc.replace_feature(fid, new_def).unwrap();
}

fn resolve_curve(doc: &PartDocument, fid: FeatureId) -> NurbsCurve3D {
    let rec = doc.features().get(fid).unwrap();
    let PartFeatureDefinition::Surfacing(def) = rec.definition() else {
        panic!("expected Surfacing feature");
    };
    let snap = doc.to_eval_snapshot();
    let op = def
        .resolve_with_snapshot(&snap, Some(fid))
        .expect("resolve_with_snapshot must succeed");
    let SurfacingOperation::Curve3D { curve, .. } = op else {
        panic!("expected Curve3D");
    };
    curve
}

fn assert_recipe_roundtrips(doc: &PartDocument, fid: FeatureId) {
    let rec = doc.features().get(fid).unwrap();
    let PartFeatureDefinition::Surfacing(def) = rec.definition() else {
        panic!("expected Surfacing feature");
    };
    assert!(def.curve_edit_recipe().is_some());
    let json = serde_json::to_string(&def.recipe()).unwrap();
    let decoded: SurfacingFeatureRecipe = serde_json::from_str(&json).unwrap();
    let restored = SurfacingFeatureDefinition::from_recipe(&decoded).unwrap();
    assert_eq!(restored.curve_edit_recipe(), def.curve_edit_recipe());
}

#[test]
fn blend_curve_recomputes_associatively_when_parent_curve_edits() {
    let mut doc = PartDocument::new(DocumentId::new(931).unwrap(), "AssocBlendCurve");
    let mut eval = PartEvaluationService::new();
    let (fid_a, key_a) = add_cv_curve(
        &mut doc,
        &mut eval,
        "CrvA",
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
        ],
    );
    let (fid_b, key_b) = add_cv_curve(
        &mut doc,
        &mut eval,
        "CrvB",
        vec![
            [6.0, 2.0, 0.0],
            [7.0, 2.0, 0.0],
            [8.0, 2.0, 0.0],
            [9.0, 2.0, 0.0],
        ],
    );
    let dto = BlendCurve {
        curve_a: SurfacingEntityRef {
            feature_id: fid_a.0,
            reference_key: key_a,
            ..Default::default()
        },
        curve_b: SurfacingEntityRef {
            feature_id: fid_b.0,
            reference_key: key_b,
            ..Default::default()
        },
        continuity_a: "g2".into(),
        continuity_b: "g2".into(),
        scale_a: "1.0".into(),
        scale_b: "1.0".into(),
        ..Default::default()
    };
    let (name, def) = wire_add_surfacing_curve(
        &mut doc,
        &mut eval,
        KIND_BLEND_CURVE,
        &serde_json::to_value(&dto).unwrap(),
    )
    .unwrap();
    let blend_id = doc.append_feature(&name, def).unwrap();
    assert_recipe_roundtrips(&doc, blend_id);
    let before = resolve_curve(&doc, blend_id);
    let (t0, _) = before.domain();
    assert!((before.eval(t0)[2] - 0.0).abs() < 1e-6);

    // Edit upstream CrvA to shift Z up by +4.0 cm.
    replace_cv_curve(
        &mut doc,
        &mut eval,
        fid_a,
        vec![
            [0.0, 0.0, 4.0],
            [1.0, 0.0, 4.0],
            [2.0, 0.0, 4.0],
            [3.0, 0.0, 4.0],
        ],
    );
    let evaluated = eval.evaluate(&mut doc).unwrap();
    assert_eq!(evaluated.evaluation().ordered_body_slots().count(), 3);
    let after = resolve_curve(&doc, blend_id);
    let (t0_after, _) = after.domain();
    assert!(
        (after.eval(t0_after)[2] - 4.0).abs() < 1e-4,
        "blendCurve must follow edited parent CrvA Z=4.0, got {:?}",
        after.eval(t0_after)
    );
}

#[test]
fn rebuild_fair_and_planarize_curve_recompute_associatively_on_parent_edit() {
    for (kind, extra_args, expected_z_after) in [
        ("rebuildCurve", json!({ "degree": 3, "spans": 3 }), 5.0_f64),
        (
            "fairCurve",
            json!({ "smoothingFactor": 0.4, "iterations": 6, "lockEndTangents": true }),
            5.0_f64,
        ),
        (
            "planarizeCurve",
            json!({ "planeOrigin": [0.0, 0.0, 0.0], "planeNormal": [0.0, 0.0, 1.0] }),
            0.0_f64,
        ),
    ] {
        let mut doc = PartDocument::new(DocumentId::new(932).unwrap(), kind);
        let mut eval = PartEvaluationService::new();
        let (parent_id, parent_key) = add_cv_curve(
            &mut doc,
            &mut eval,
            "ParentCrv",
            vec![
                [0.0, 0.0, 0.0],
                [2.0, 1.0, 0.5],
                [4.0, 0.8, 0.8],
                [6.0, 0.0, 0.2],
            ],
        );
        let mut payload = extra_args;
        payload["curveRef"] = json!({ "featureId": parent_id.0, "referenceKey": parent_key });
        let (name, def) = wire_add_surfacing_align(&mut doc, &mut eval, kind, &payload).unwrap();
        let PartFeatureDefinition::Surfacing(ref s) = def else {
            panic!("expected Surfacing");
        };
        assert!(s.reads().keys.contains(&FeatureReadKey::Feature(parent_id)));
        let child_id = doc.append_feature(&name, def).unwrap();
        assert_recipe_roundtrips(&doc, child_id);
        let before = resolve_curve(&doc, child_id);
        let (_, t1) = before.domain();
        let before_end = before.eval(t1);

        // Shift parent curve by +10 in X and +5 in Z.
        replace_cv_curve(
            &mut doc,
            &mut eval,
            parent_id,
            vec![
                [10.0, 0.0, 5.0],
                [12.0, 1.0, 5.5],
                [14.0, 0.8, 5.8],
                [16.0, 0.0, 5.0],
            ],
        );
        let evaluated = eval.evaluate(&mut doc).unwrap();
        // In-place curve edits supersede the parent curve body.
        assert_eq!(evaluated.evaluation().ordered_body_slots().count(), 1);
        let after = resolve_curve(&doc, child_id);
        let (_, t1_after) = after.domain();
        let after_end = after.eval(t1_after);
        assert!(
            (after_end[0] - before_end[0] - 10.0).abs() < 1e-2,
            "{kind}: expected X shift +10.0, before={before_end:?} after={after_end:?}"
        );
        assert!(
            (after_end[2] - expected_z_after).abs() < 1e-2,
            "{kind}: expected Z={expected_z_after}, got {after_end:?}"
        );
    }
}

#[test]
fn mesh_operations_record_reads_and_supersede_target_body_in_place() {
    let mut doc = PartDocument::new(DocumentId::new(933).unwrap(), "MeshProvenance");
    let mut eval = PartEvaluationService::new();
    let plane_payload = json!({
        "name": "TargetSurf",
        "shape": "plane",
        "origin": [0.0, 0.0, 0.0],
        "width": 6.0,
        "height": 4.0,
        "degree": 3
    });
    let (pname, pdef) =
        wire_add_surfacing_primary(&mut doc, &mut eval, "surfacePrimitive", &plane_payload)
            .unwrap();
    let surf_id = doc.append_feature(&pname, pdef).unwrap();
    let evaluated = eval.evaluate(&mut doc).unwrap();
    let (_, solid) = evaluated.evaluation().ordered_body_slots().next().unwrap();
    let body_key = hex_key(
        solid
            .body_reference_key(evaluated.scope(), evaluated.document_guid())
            .unwrap(),
    );

    let smooth_payload = json!({
        "name": "SmoothedBody",
        "targetRef": { "featureId": surf_id.0, "bodyKey": body_key },
        "iterations": 2,
        "factor": 0.4
    });
    let (mname, mdef) =
        wire_add_surfacing_mesh(&mut doc, &mut eval, "meshSmooth", &smooth_payload).unwrap();
    let PartFeatureDefinition::Surfacing(ref s) = mdef else {
        panic!("expected Surfacing");
    };
    assert!(s.reads().keys.contains(&FeatureReadKey::Feature(surf_id)));
    assert_eq!(s.in_place_target_feature_id(), Some(surf_id));
    doc.append_feature(&mname, mdef).unwrap();
    let after = eval.evaluate(&mut doc).unwrap();
    assert_eq!(
        after.evaluation().ordered_body_slots().count(),
        1,
        "meshSmooth on canonical targetRef must supersede target body in place"
    );
}

#[test]
fn subd_conversion_records_reads_and_supersedes_target_body_in_place() {
    let mut doc = PartDocument::new(DocumentId::new(934).unwrap(), "SubdProvenance");
    let mut eval = PartEvaluationService::new();
    let cube_payload = json!({
        "name": "BaseSubd",
        "vertices": [
            [-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]
        ],
        "faces": [
            [0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4],
            [2, 3, 7, 6], [1, 2, 6, 5], [3, 0, 4, 7]
        ],
        "subdivLevels": 2
    });
    let (sname, sdef) =
        wire_add_surfacing_subd(&mut doc, &mut eval, "subdSurface", &cube_payload).unwrap();
    let subd_id = doc.append_feature(&sname, sdef).unwrap();
    let evaluated = eval.evaluate(&mut doc).unwrap();
    let (_, solid) = evaluated.evaluation().ordered_body_slots().next().unwrap();
    let body_key = hex_key(
        solid
            .body_reference_key(evaluated.scope(), evaluated.document_guid())
            .unwrap(),
    );

    let convert_payload = json!({
        "name": "RefinedSubd",
        "targetRef": { "featureId": subd_id.0, "bodyKey": body_key },
        "subdivLevels": 2,
        "edgeCreases": [{ "v0": 4, "v1": 5, "sharpness": 0.5 }]
    });
    let (cname, cdef) = wire_add_surfacing_subd(
        &mut doc,
        &mut eval,
        "convertFreeformToNurbs",
        &convert_payload,
    )
    .unwrap();
    let PartFeatureDefinition::Surfacing(ref s) = cdef else {
        panic!("expected Surfacing");
    };
    assert!(s.reads().keys.contains(&FeatureReadKey::Feature(subd_id)));
    assert_eq!(s.in_place_target_feature_id(), Some(subd_id));
    doc.append_feature(&cname, cdef).unwrap();
    let after = eval.evaluate(&mut doc).unwrap();
    assert_eq!(
        after.evaluation().ordered_body_slots().count(),
        1,
        "convertFreeformToNurbs on canonical targetRef must supersede target body in place"
    );
}
