// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests verifying canonical `oblikovati_api::wire::featureargs` DTO deserialization
//! across F02/F03/F07/F10/F12 surfacing wire handlers (#4347).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{FeatureId, part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        wire_surfacing::wire_add_surfacing, wire_surfacing_align::wire_add_surfacing_align,
        wire_surfacing_curves::wire_add_surfacing_curve,
        wire_surfacing_deform::wire_add_surfacing_deform,
        wire_surfacing_primary::wire_add_surfacing_primary,
        wire_surfacing_subd::wire_add_surfacing_subd,
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::wire::featureargs::{
    AlignSurface, BlendCurve, CvCurve, CvSculpt, CvSculptDelta, CvSculptFalloff, Deform,
    EditPointCurve, FairSurface, KIND_ALIGN_SURFACE, KIND_BLEND_CURVE, KIND_CV_CURVE,
    KIND_CV_SCULPT, KIND_DEFORM, KIND_EDIT_POINT_CURVE, KIND_FAIR_SURFACE, KIND_REBUILD_SURFACE,
    RebuildSurface, SurfacingEntityRef,
};
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

fn new_doc() -> (PartDocument, PartEvaluationService) {
    (
        PartDocument::new(DocumentId::new(921).unwrap(), "SurfacingDtoTests"),
        PartEvaluationService::new(),
    )
}

fn add_plane_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    name: &str,
    origin: [f64; 3],
) -> (FeatureId, String, String) {
    let payload = json!({
        "name": name,
        "shape": "plane",
        "origin": origin,
        "width": 6.0,
        "height": 4.0,
        "degree": 3
    });
    let (fname, def) = wire_add_surfacing_primary(doc, eval, "surfacePrimitive", &payload).unwrap();
    let fid = doc.append_feature(&fname, def).unwrap();
    let evaluated = eval.evaluate(doc).unwrap();
    let (_, solid) = evaluated
        .evaluation()
        .ordered_body_slots()
        .find(|((slot_fid, _), _)| *slot_fid == fid)
        .unwrap();
    let body_key = hex_key(
        solid
            .body_reference_key(evaluated.scope(), evaluated.document_guid())
            .unwrap(),
    );
    let face_key = hex_key(
        &solid
            .face_reference_keys(evaluated.scope(), evaluated.document_guid())
            .unwrap()[0],
    );
    (fid, body_key, face_key)
}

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

#[test]
fn deform_deserializes_canonical_axis_vectors_and_rejects_non_axis() {
    let (mut doc, mut eval) = new_doc();
    let (fid, body_key, _) = add_plane_surface(&mut doc, &mut eval, "Base", [0.0, 0.0, 0.0]);

    for (axis_vec, expected_idx) in [
        (vec![1.0, 0.0, 0.0], 0u8),
        (vec![0.0, -2.0, 0.0], 1u8),
        (vec![0.0, 0.0, 1.0], 2u8),
        (vec![1.0, 2.0, 3.0, 0.0, 1.0, 0.0], 1u8),
    ] {
        let dto = Deform {
            mode: "bend".into(),
            target_feature_id: fid.0,
            target_body_key: body_key.clone(),
            axis: Some(axis_vec),
            magnitude: "15".into(),
            range_min: "0.1".into(),
            range_max: "0.9".into(),
            lattice_counts: [3, 3, 2],
            ..Default::default()
        };
        let payload = serde_json::to_value(&dto).unwrap();
        let (_, def) = wire_add_surfacing_deform(&mut doc, &mut eval, KIND_DEFORM, &payload)
            .expect("canonical Deform must succeed");
        let PartFeatureDefinition::Surfacing(s) = def else {
            panic!("expected Surfacing");
        };
        let SurfacingOperation::DeformSurface { axis, .. } = s.operation() else {
            panic!("expected DeformSurface");
        };
        assert_eq!(*axis, expected_idx);
        assert_eq!(s.in_place_target_feature_id(), Some(fid));
    }

    let bad = Deform {
        mode: "bend".into(),
        target_feature_id: fid.0,
        target_body_key: body_key,
        axis: Some(vec![1.0, 1.0, 0.0]),
        magnitude: "15".into(),
        lattice_counts: [3, 3, 2],
        ..Default::default()
    };
    let err = wire_add_surfacing_deform(
        &mut doc,
        &mut eval,
        KIND_DEFORM,
        &serde_json::to_value(&bad).unwrap(),
    )
    .expect_err("diagonal axis vector must decline");
    assert!(err.to_string().contains("principal axis"), "{err}");
}

#[test]
fn cv_sculpt_deserializes_canonical_dto_with_falloff() {
    let (mut doc, mut eval) = new_doc();
    let (fid, _, face_key) = add_plane_surface(&mut doc, &mut eval, "Hood", [0.0, 0.0, 0.0]);
    let dto = CvSculpt {
        target_feature_id: fid.0,
        target_face_key: face_key,
        frame: "uvn".into(),
        deltas: Some(vec![CvSculptDelta {
            u: 1,
            v: 1,
            delta: [0.0, 0.0, 1.2],
            delta_expr: [String::new(), String::new(), String::new()],
            weight: None,
        }]),
        falloff: Some(Box::new(CvSculptFalloff {
            radius: "5 cm".into(),
            shape: "smooth".into(),
        })),
        symmetry_work_plane_ref: String::new(),
    };
    let payload = serde_json::to_value(&dto).unwrap();
    let (_, def) = wire_add_surfacing(&mut doc, &mut eval, KIND_CV_SCULPT, &payload)
        .expect("canonical CvSculpt must succeed");
    let PartFeatureDefinition::Surfacing(s) = def else {
        panic!("expected Surfacing");
    };
    assert_eq!(s.in_place_target_feature_id(), Some(fid));
    let SurfacingOperation::CvSculpt { offsets, .. } = s.operation() else {
        panic!("expected CvSculpt");
    };
    assert!(!offsets.is_empty());
}

#[test]
fn curves_deserialize_canonical_cv_edit_point_and_blend_dtos() {
    let (mut doc, mut eval) = new_doc();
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

    let ep = EditPointCurve {
        degree: 3,
        points: Some(vec![
            Some(vec![0.0, 1.0, 0.0]),
            Some(vec![2.0, 1.5, 0.3]),
            Some(vec![4.0, 1.2, 0.6]),
            Some(vec![6.0, 1.0, 0.0]),
        ]),
        ..Default::default()
    };
    let (_, ep_def) = wire_add_surfacing_curve(
        &mut doc,
        &mut eval,
        KIND_EDIT_POINT_CURVE,
        &serde_json::to_value(&ep).unwrap(),
    )
    .expect("canonical EditPointCurve must succeed");
    assert!(matches!(ep_def, PartFeatureDefinition::Surfacing(_)));

    let blend = BlendCurve {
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
    let (_, blend_def) = wire_add_surfacing_curve(
        &mut doc,
        &mut eval,
        KIND_BLEND_CURVE,
        &serde_json::to_value(&blend).unwrap(),
    )
    .expect("canonical BlendCurve must succeed");
    let PartFeatureDefinition::Surfacing(s) = blend_def else {
        panic!("expected Surfacing");
    };
    assert_eq!(s.input_refs().sketch_curve_refs.len(), 2);
}

#[test]
fn align_rebuild_fair_and_subd_deserialize_canonical_dtos() {
    let (mut doc, mut eval) = new_doc();
    let (fid_m, _, face_m) = add_plane_surface(&mut doc, &mut eval, "Master", [0.0, 0.0, 0.0]);
    let (fid_s, _, face_s) = add_plane_surface(&mut doc, &mut eval, "Slave", [6.0, 0.0, 0.2]);

    let align = AlignSurface {
        master_feature_id: fid_m.0,
        master_face_key: face_m,
        master_edge_key: "uMax".into(),
        slave_feature_id: fid_s.0,
        slave_face_key: face_s.clone(),
        slave_edge_key: "uMin".into(),
        continuity: "g2".into(),
        modify_mode: "project".into(),
        tangent_scale: "1.0".into(),
        curvature_scale: "1.0".into(),
    };
    let (_, align_def) = wire_add_surfacing_align(
        &mut doc,
        &mut eval,
        KIND_ALIGN_SURFACE,
        &serde_json::to_value(&align).unwrap(),
    )
    .expect("canonical AlignSurface");
    let PartFeatureDefinition::Surfacing(s_align) = align_def else {
        panic!("expected Surfacing");
    };
    assert_eq!(s_align.in_place_target_feature_id(), Some(fid_s));

    let rebuild = RebuildSurface {
        target_feature_id: fid_s.0,
        target_face_key: face_s.clone(),
        degree_u: 3,
        degree_v: 3,
        spans_u: 2,
        spans_v: 2,
        non_rational: false,
        max_deviation: "0.5 mm".into(),
    };
    assert!(
        wire_add_surfacing_align(
            &mut doc,
            &mut eval,
            KIND_REBUILD_SURFACE,
            &serde_json::to_value(&rebuild).unwrap(),
        )
        .is_ok()
    );

    let fair = FairSurface {
        target_feature_id: fid_s.0,
        target_face_key: face_s,
        smoothing_factor: "0.4".into(),
        iterations: 6,
        lock_boundary: true,
        smooth_u: Some(Box::new(true)),
        smooth_v: Some(Box::new(true)),
        edge_influence: "1.0".into(),
        ..Default::default()
    };
    assert!(
        wire_add_surfacing_align(
            &mut doc,
            &mut eval,
            KIND_FAIR_SURFACE,
            &serde_json::to_value(&fair).unwrap(),
        )
        .is_ok()
    );

    let subd_payload: Value = json!({
        "name": "CubeSubd",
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
    wire_add_surfacing_subd(&mut doc, &mut eval, "subdSurface", &subd_payload)
        .expect("subdSurface must succeed");
}
