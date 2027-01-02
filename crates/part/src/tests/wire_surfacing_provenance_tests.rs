// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests proving `#4261` surfacing wire provenance using canonical
//! `oblikovati_api::wire::featureargs` DTOs: `(FeatureId, ReferenceKey)` resolution,
//! `reads()` parent dependency recording, in-place target body supersession, and rejection of
//! empty/mismatched refs.

use crate::{
    PartDocument, PartEvaluationService, PartFeatureSlice,
    feature::{FeatureId, FeatureReadKey},
};
use oblikovati_api::wire::{
    featureargs::{
        self, AlignSurface, CvSculpt, CvSculptDelta, Deform, FairSurface, NetworkSurface,
        RebuildSurface, SurfaceOffset,
    },
    *,
};
use oblikovati_foundation::DocumentId;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

fn call_part<T: DeserializeOwned>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    payload: &Value,
) -> T {
    let raw = serde_json::to_string(payload).expect("encode");
    let reply = PartFeatureSlice::dispatch_wire(doc, eval, method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_str(&reply).expect("decode")
}

fn call_part_err(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    payload: &Value,
) -> String {
    let raw = serde_json::to_string(payload).expect("encode");
    PartFeatureSlice::dispatch_wire(doc, eval, method, &raw)
        .expect_err("expected error")
        .to_string()
}

fn add_dto<T: featureargs::Arg + Serialize>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    dto: &T,
) -> FeatureInfo {
    call_part(
        doc,
        eval,
        METHOD_FEATURES_ADD,
        &json!({ "kind": dto.kind(), "args": dto }),
    )
}

fn add_network_plane(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    x0: f64,
) -> (u64, String) {
    let row = |y: f64| {
        Some(vec![
            Some(vec![x0, y, 0.0]),
            Some(vec![x0 + 2.0, y, 0.0]),
            Some(vec![x0 + 4.0, y, 0.0]),
            Some(vec![x0 + 6.0, y, 0.0]),
        ])
    };
    let info = add_dto(
        doc,
        eval,
        &NetworkSurface {
            u_curves: Some(vec![row(0.0), row(1.5), row(3.0), row(4.0)]),
            v_curves: None,
            ..Default::default()
        },
    );
    let key = body_key_for_last(doc, eval);
    (info.id, key)
}

fn body_key_for_last(doc: &mut PartDocument, eval: &mut PartEvaluationService) -> String {
    let list: BodyListResult = call_part(doc, eval, METHOD_BODY_LIST, &json!({}));
    list.bodies
        .unwrap_or_default()
        .last()
        .map(|b| b.key.clone())
        .unwrap_or_default()
}

fn live_body_count(doc: &mut PartDocument, eval: &mut PartEvaluationService) -> usize {
    let list: BodyListResult = call_part(doc, eval, METHOD_BODY_LIST, &json!({}));
    list.bodies.unwrap_or_default().len()
}

#[test]
fn surfacing_offset_records_reads_against_latest_surface() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "PrimaryProvenance");
    let mut eval = PartEvaluationService::new();
    let (base_id, _) = add_network_plane(&mut doc, &mut eval, 0.0);

    let offset = add_dto(
        &mut doc,
        &mut eval,
        &SurfaceOffset {
            distance: "1.25 cm".into(),
            ..Default::default()
        },
    );
    let off_feat = doc.features().get(FeatureId(offset.id)).expect("offset");
    assert!(
        off_feat
            .reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(base_id)))
    );
}

#[test]
fn surfacing_in_place_edits_record_reads_and_supersede_consumed_bodies() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Supersession");
    let mut eval = PartEvaluationService::new();
    let (base_id, base_key) = add_network_plane(&mut doc, &mut eval, 0.0);
    assert_eq!(live_body_count(&mut doc, &mut eval), 1);

    let sculpt = add_dto(
        &mut doc,
        &mut eval,
        &CvSculpt {
            target_feature_id: base_id,
            target_face_key: base_key,
            frame: "uvn".into(),
            deltas: Some(vec![CvSculptDelta {
                u: 1,
                v: 1,
                delta: [0.0, 0.0, 0.5],
                delta_expr: [String::new(), String::new(), String::new()],
                weight: None,
            }]),
            ..Default::default()
        },
    );
    assert_eq!(live_body_count(&mut doc, &mut eval), 1);
    assert!(
        doc.features()
            .get(FeatureId(sculpt.id))
            .unwrap()
            .reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(base_id)))
    );

    let sculpt_key = body_key_for_last(&mut doc, &mut eval);
    let rebuilt = add_dto(
        &mut doc,
        &mut eval,
        &RebuildSurface {
            target_feature_id: sculpt.id,
            target_face_key: sculpt_key,
            degree_u: 3,
            degree_v: 3,
            spans_u: 2,
            spans_v: 2,
            ..Default::default()
        },
    );
    assert_eq!(live_body_count(&mut doc, &mut eval), 1);
    assert!(
        doc.features()
            .get(FeatureId(rebuilt.id))
            .unwrap()
            .reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(sculpt.id)))
    );

    let rebuilt_key = body_key_for_last(&mut doc, &mut eval);
    let faired = add_dto(
        &mut doc,
        &mut eval,
        &FairSurface {
            target_feature_id: rebuilt.id,
            target_face_key: rebuilt_key,
            smoothing_factor: "0.4".into(),
            iterations: 4,
            lock_boundary: true,
            ..Default::default()
        },
    );
    assert_eq!(live_body_count(&mut doc, &mut eval), 1);

    let fair_key = body_key_for_last(&mut doc, &mut eval);
    let _deformed = add_dto(
        &mut doc,
        &mut eval,
        &Deform {
            mode: "bend".into(),
            target_feature_id: faired.id,
            target_body_key: fair_key,
            axis: Some(vec![1.0, 0.0, 0.0]),
            axis_origin: Some(vec![0.0, 0.0, 0.0]),
            magnitude: "15.0".into(),
            range_min: "0.0".into(),
            range_max: "1.0".into(),
            lattice_counts: [0, 0, 0],
            ..Default::default()
        },
    );
    assert_eq!(live_body_count(&mut doc, &mut eval), 1);

    let (slave_id, slave_key) = add_network_plane(&mut doc, &mut eval, 6.0);
    assert_eq!(live_body_count(&mut doc, &mut eval), 2);
    let list: BodyListResult = call_part(&mut doc, &mut eval, METHOD_BODY_LIST, &json!({}));
    let master_key = list.bodies.unwrap()[0].key.clone();
    let aligned = add_dto(
        &mut doc,
        &mut eval,
        &AlignSurface {
            master_feature_id: 0,
            master_face_key: master_key,
            master_edge_key: "uMax".into(),
            slave_feature_id: slave_id,
            slave_face_key: slave_key,
            slave_edge_key: "uMin".into(),
            continuity: "g2".into(),
            ..Default::default()
        },
    );
    assert_eq!(live_body_count(&mut doc, &mut eval), 2);
    let align_reads = doc
        .features()
        .get(FeatureId(aligned.id))
        .unwrap()
        .reads()
        .keys()
        .clone();
    assert!(align_reads.contains(&FeatureReadKey::Feature(FeatureId(slave_id))));
}

#[test]
fn surfacing_wire_rejects_empty_refs_and_mismatched_feature_id() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "RejectBadRefs");
    let mut eval = PartEvaluationService::new();

    let err_cv = call_part_err(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": featureargs::KIND_CV_SCULPT,
            "args": CvSculpt {
                deltas: Some(vec![CvSculptDelta {
                    u: 0,
                    v: 0,
                    delta: [0.0, 0.0, 1.0],
                    delta_expr: [String::new(), String::new(), String::new()],
                    weight: None,
                }]),
                ..Default::default()
            }
        }),
    );
    assert!(err_cv.contains("featureId"), "unexpected: {err_cv}");

    let (p1_id, _) = add_network_plane(&mut doc, &mut eval, 0.0);
    let (_, p2_key) = add_network_plane(&mut doc, &mut eval, 8.0);
    let err_mismatch = call_part_err(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": featureargs::KIND_DEFORM,
            "args": Deform {
                mode: "bend".into(),
                target_feature_id: p1_id,
                target_body_key: p2_key,
                magnitude: "10".into(),
                ..Default::default()
            }
        }),
    );
    assert!(
        err_mismatch.contains("owned by featureId"),
        "unexpected: {err_mismatch}"
    );
}
