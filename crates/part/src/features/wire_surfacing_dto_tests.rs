// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests verifying canonical `oblikovati_api::wire::featureargs` DTO deserialization,
//! `#4254` explicit-zero rejection, `#4259` `axisOrigin` persistence, and rejection of
//! uncontracted surfacing kind strings (#4347).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{FeatureId, part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::{
        PartFeatureSlice,
        wire_surfacing::wire_add_cv_sculpt,
        wire_surfacing_align::{
            wire_add_align_surface, wire_add_fair_surface, wire_add_rebuild_surface,
        },
        wire_surfacing_curves::{
            wire_add_blend_curve, wire_add_cv_curve, wire_add_edit_point_curve,
        },
        wire_surfacing_deform::wire_add_deform,
        wire_surfacing_fillets::wire_add_surface_fillet,
        wire_surfacing_primary::wire_add_network_surface,
        wire_surfacing_subd::wire_add_freeform_box,
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::wire::{
    METHOD_FEATURES_ADD,
    featureargs::{
        AlignSurface, BlendCurve, CvCurve, CvSculpt, CvSculptDelta, CvSculptFalloff, Deform,
        EditPointCurve, FairSurface, FreeformBox, NetworkSurface, RebuildSurface, SurfaceFillet,
        SurfacingEntityRef,
    },
};
use oblikovati_foundation::DocumentId;
use serde_json::json;

fn new_doc() -> (PartDocument, PartEvaluationService) {
    (
        PartDocument::new(DocumentId::new(921).unwrap(), "SurfacingDtoTests"),
        PartEvaluationService::new(),
    )
}

fn add_network_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    x0: f64,
    z0: f64,
) -> (FeatureId, String, String) {
    let row = |y: f64| {
        Some(vec![
            Some(vec![x0, y, z0]),
            Some(vec![x0 + 2.0, y, z0]),
            Some(vec![x0 + 4.0, y, z0]),
            Some(vec![x0 + 6.0, y, z0]),
        ])
    };
    let dto = NetworkSurface {
        u_curves: Some(vec![row(0.0), row(1.5), row(3.0), row(4.0)]),
        v_curves: None,
    };
    let (fname, def) =
        wire_add_network_surface(doc, eval, &serde_json::to_value(&dto).unwrap()).unwrap();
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
    pts: Vec<[f64; 3]>,
) -> (FeatureId, String) {
    let dto = CvCurve {
        degree: 3,
        points: Some(pts.into_iter().map(|p| Some(p.to_vec())).collect()),
        ..Default::default()
    };
    let (fname, def) = wire_add_cv_curve(doc, eval, &serde_json::to_value(&dto).unwrap()).unwrap();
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
fn deform_deserializes_canonical_axis_and_preserves_axis_origin() {
    let (mut doc, mut eval) = new_doc();
    let (fid, body_key, _) = add_network_patch(&mut doc, &mut eval, 0.0, 0.0);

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
            axis_origin: Some(vec![2.0, 1.0, 0.5]),
            magnitude: "15".into(),
            range_min: "0.1".into(),
            range_max: "0.9".into(),
            lattice_counts: [3, 3, 2],
        };
        let (_, def) =
            wire_add_deform(&mut doc, &mut eval, &serde_json::to_value(&dto).unwrap()).unwrap();
        let PartFeatureDefinition::Surfacing(s) = def else {
            panic!("expected Surfacing");
        };
        let SurfacingOperation::DeformSurface {
            axis, axis_origin, ..
        } = s.operation()
        else {
            panic!("expected DeformSurface");
        };
        assert_eq!(*axis, expected_idx);
        assert_eq!(*axis_origin, Some([2.0, 1.0, 0.5]));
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
    let err = wire_add_deform(&mut doc, &mut eval, &serde_json::to_value(&bad).unwrap())
        .expect_err("diagonal axis vector must decline");
    assert!(err.to_string().contains("principal axis"), "{err}");
}

#[test]
fn cv_sculpt_deserializes_canonical_dto_with_falloff() {
    let (mut doc, mut eval) = new_doc();
    let (fid, _, face_key) = add_network_patch(&mut doc, &mut eval, 0.0, 0.0);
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
    let (_, def) =
        wire_add_cv_sculpt(&mut doc, &mut eval, &serde_json::to_value(&dto).unwrap()).unwrap();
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
    let (_, ep_def) =
        wire_add_edit_point_curve(&mut doc, &mut eval, &serde_json::to_value(&ep).unwrap())
            .unwrap();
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
    let (_, blend_def) =
        wire_add_blend_curve(&mut doc, &mut eval, &serde_json::to_value(&blend).unwrap()).unwrap();
    let PartFeatureDefinition::Surfacing(s) = blend_def else {
        panic!("expected Surfacing");
    };
    assert_eq!(s.input_refs().sketch_curve_refs.len(), 2);
}

#[test]
fn align_rebuild_fair_and_freeform_deserialize_canonical_dtos_and_reject_explicit_zeros() {
    let (mut doc, mut eval) = new_doc();
    let (fid_m, _, face_m) = add_network_patch(&mut doc, &mut eval, 0.0, 0.0);
    let (fid_s, _, face_s) = add_network_patch(&mut doc, &mut eval, 6.0, 0.2);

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
    let (_, align_def) =
        wire_add_align_surface(&mut doc, &mut eval, &serde_json::to_value(&align).unwrap())
            .unwrap();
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
    wire_add_rebuild_surface(
        &mut doc,
        &mut eval,
        &serde_json::to_value(&rebuild).unwrap(),
    )
    .expect("canonical RebuildSurface");

    // #4254: explicit degreeU: 0 and degreeV: 0 must be rejected (not silently defaulted to 3).
    let zero_du = json!({
        "targetFeatureId": fid_s.0,
        "targetFaceKey": face_s,
        "degreeU": 0,
        "degreeV": 3,
        "spansU": 2,
        "spansV": 2
    });
    let err_du = wire_add_rebuild_surface(&mut doc, &mut eval, &zero_du)
        .expect_err("explicit degreeU: 0 must decline");
    assert!(err_du.to_string().contains("got 0"), "{err_du}");

    let zero_dv = json!({
        "targetFeatureId": fid_s.0,
        "targetFaceKey": face_s,
        "degreeU": 3,
        "degreeV": 0,
        "spansU": 2,
        "spansV": 2
    });
    let err_dv = wire_add_rebuild_surface(&mut doc, &mut eval, &zero_dv)
        .expect_err("explicit degreeV: 0 must decline");
    assert!(err_dv.to_string().contains("got 0"), "{err_dv}");

    let fair = FairSurface {
        target_feature_id: fid_s.0,
        target_face_key: face_s.clone(),
        smoothing_factor: "0.4".into(),
        iterations: 6,
        lock_boundary: true,
        smooth_u: Some(Box::new(true)),
        smooth_v: Some(Box::new(true)),
        edge_influence: "1.0".into(),
        ..Default::default()
    };
    wire_add_fair_surface(&mut doc, &mut eval, &serde_json::to_value(&fair).unwrap())
        .expect("canonical FairSurface");

    // #4254: explicit iterations: 0 must be rejected (not silently defaulted to 10).
    let zero_iters = json!({
        "targetFeatureId": fid_s.0,
        "targetFaceKey": face_s,
        "smoothingFactor": "0.4",
        "iterations": 0
    });
    let err_iters = wire_add_fair_surface(&mut doc, &mut eval, &zero_iters)
        .expect_err("explicit iterations: 0 must decline");
    assert!(err_iters.to_string().contains("got 0"), "{err_iters}");

    let ff_box = FreeformBox {
        size_x: "4 cm".into(),
        size_y: "4 cm".into(),
        size_z: "4 cm".into(),
        level: 2,
    };
    wire_add_freeform_box(&mut doc, &mut eval, &serde_json::to_value(&ff_box).unwrap())
        .expect("canonical FreeformBox");
}

#[test]
fn surface_fillet_rejects_inline_spec_bypass_and_uncontracted_kinds_decline() {
    let (mut doc, mut eval) = new_doc();
    let inline_spec = json!({ "spec": { "radius": 1.0 } });
    let err = wire_add_surface_fillet(&mut doc, &mut eval, &inline_spec)
        .expect_err("inline spec bypass must be rejected");
    assert!(err.to_string().contains("setA"), "{err}");

    let empty_sets = SurfaceFillet {
        radius: "1 cm".into(),
        ..Default::default()
    };
    assert!(
        wire_add_surface_fillet(
            &mut doc,
            &mut eval,
            &serde_json::to_value(&empty_sets).unwrap()
        )
        .is_err()
    );

    for legacy in [
        "skin",
        "rail",
        "square",
        "surfacePrimitive",
        "freeformBlend",
        "flange",
        "trimSurface",
        "extendSurface",
        "subdSurface",
        "meshSmooth",
        "bendDeform",
    ] {
        let req = json!({ "kind": legacy, "args": {} }).to_string();
        assert!(
            PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_ADD, &req)
                .is_err(),
            "uncontracted kind {legacy:?} must decline"
        );
    }
}
