// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests proving associative curve blend recomputation and canonical surfacing provenance
//! when upstream parents edit (#4250, #4254, #4261).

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
        wire_surfacing_align::wire_add_rebuild_surface,
        wire_surfacing_curves::{wire_add_blend_curve, wire_add_cv_curve},
        wire_surfacing_fill::wire_add_fit_surface,
        wire_surfacing_network::wire_add_network_surface,
        wire_surfacing_subd::{wire_add_convert_to_base_feature, wire_add_freeform_box},
    },
    kernel::body_queries::hex_key,
    surfacing::NurbsCurve3D,
};
use oblikovati_api::wire::featureargs::{
    BlendCurve, ConvertToBaseFeature, CvCurve, FitSurface, FreeformBox, NetworkSurface,
    RebuildSurface, SurfacingEntityRef,
};
use oblikovati_foundation::DocumentId;

fn add_cv_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    pts: Vec<[f64; 3]>,
) -> (FeatureId, String) {
    let dto = CvCurve {
        degree: 3,
        points: Some(pts.into_iter().map(|p| Some(p.to_vec())).collect()),
        ..Default::default()
    };
    let (prefix, def) = wire_add_cv_curve(doc, eval, &serde_json::to_value(&dto).unwrap()).unwrap();
    let fname = super::wire::next_feature_name(doc, &prefix);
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
    let (_, new_def) = wire_add_cv_curve(doc, eval, &serde_json::to_value(&dto).unwrap()).unwrap();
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
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.5, 0.0],
            [2.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
        ],
    );
    let (fid_b, key_b) = add_cv_curve(
        &mut doc,
        &mut eval,
        vec![
            [6.0, 2.0, 0.0],
            [7.0, 2.5, 0.0],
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
    let (name, def) =
        wire_add_blend_curve(&mut doc, &mut eval, &serde_json::to_value(&dto).unwrap()).unwrap();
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
            [1.0, 0.5, 4.0],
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
fn rebuild_and_fit_surface_record_reads_and_freeform_converts_to_base_feature() {
    let mut doc = PartDocument::new(DocumentId::new(933).unwrap(), "CanonicalProvenance");
    let mut eval = PartEvaluationService::new();
    let row = |y: f64| {
        Some(vec![
            Some(vec![0.0, y, 0.0]),
            Some(vec![2.0, y, 0.2]),
            Some(vec![4.0, y, 0.2]),
            Some(vec![6.0, y, 0.0]),
        ])
    };
    let net = NetworkSurface {
        u_curves: Some(vec![row(0.0), row(1.5), row(3.0), row(4.0)]),
        v_curves: None,
        ..Default::default()
    };
    let (pname, pdef) =
        wire_add_network_surface(&mut doc, &mut eval, &serde_json::to_value(&net).unwrap())
            .unwrap();
    let surf_id = doc.append_feature(&pname, pdef).unwrap();
    let evaluated = eval.evaluate(&mut doc).unwrap();
    let (_, solid) = evaluated.evaluation().ordered_body_slots().next().unwrap();
    let face_key = hex_key(
        &solid
            .face_reference_keys(evaluated.scope(), evaluated.document_guid())
            .unwrap()[0],
    );

    let rebuild = RebuildSurface {
        target_feature_id: surf_id.0,
        target_face_key: face_key,
        degree_u: 3,
        degree_v: 3,
        spans_u: 2,
        spans_v: 2,
        ..Default::default()
    };
    let (rname, rdef) = wire_add_rebuild_surface(
        &mut doc,
        &mut eval,
        &serde_json::to_value(&rebuild).unwrap(),
    )
    .unwrap();
    let PartFeatureDefinition::Surfacing(ref s) = rdef else {
        panic!("expected Surfacing");
    };
    assert!(s.reads().keys.contains(&FeatureReadKey::Feature(surf_id)));
    assert_eq!(s.in_place_target_feature_id(), Some(surf_id));
    let rebuild_id = doc.append_feature(&rname, rdef).unwrap();
    assert_eq!(
        eval.evaluate(&mut doc)
            .unwrap()
            .evaluation()
            .ordered_body_slots()
            .count(),
        1
    );

    let fit = FitSurface {
        cloud: rname.clone(),
        degree: 3,
        nu: 4,
        nv: 4,
        ..Default::default()
    };
    let (fname, fdef) =
        wire_add_fit_surface(&mut doc, &mut eval, &serde_json::to_value(&fit).unwrap()).unwrap();
    let PartFeatureDefinition::Surfacing(ref fs) = fdef else {
        panic!("expected Surfacing");
    };
    assert!(
        fs.reads()
            .keys
            .contains(&FeatureReadKey::Feature(rebuild_id))
    );
    doc.append_feature(&fname, fdef).unwrap();

    let ff_box = FreeformBox {
        size_x: "4 cm".into(),
        size_y: "4 cm".into(),
        size_z: "4 cm".into(),
        level: 2,
        ..Default::default()
    };
    let (bname, bdef) =
        wire_add_freeform_box(&mut doc, &mut eval, &serde_json::to_value(&ff_box).unwrap())
            .unwrap();
    doc.append_feature(&bname, bdef).unwrap();
    let ev2 = eval.evaluate(&mut doc).unwrap();
    let (_, last_solid) = ev2.evaluation().ordered_body_slots().last().unwrap();
    let ff_key = hex_key(
        last_solid
            .body_reference_key(ev2.scope(), ev2.document_guid())
            .unwrap(),
    );
    let convert = ConvertToBaseFeature {
        body_key: ff_key,
        body_index: None,
        name: "BakedForm".into(),
    };
    let (prefix, cdef) = wire_add_convert_to_base_feature(
        &mut doc,
        &mut eval,
        &serde_json::to_value(&convert).unwrap(),
    )
    .unwrap();
    assert!(matches!(cdef, PartFeatureDefinition::NonParametricBase(_)));
    assert_eq!(prefix, "Base");
    doc.append_feature(&convert.name, cdef).unwrap();
    assert!(eval.evaluate(&mut doc).is_ok());
}
