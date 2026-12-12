// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests proving `#4261` surfacing wire provenance: `(FeatureId, ReferenceKey)` resolution,
//! `reads()` parent dependency recording, in-place target body supersession, and rejection of
//! raw inline NURBS JSON geometry.

use crate::{
    PartDocument, PartEvaluationService, PartFeatureSlice,
    feature::{FeatureId, FeatureReadKey},
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DocumentId;
use serde::de::DeserializeOwned;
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

fn add_line_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    name: &str,
    a: [f64; 3],
    b: [f64; 3],
) -> (u64, String) {
    let info: FeatureInfo = call_part(
        doc,
        eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "cvCurve",
            "args": { "name": name, "degree": 1, "controlPoints": [a, b] }
        }),
    );
    let key = body_key_for_last(doc, eval);
    (info.id, key)
}

fn add_plane(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    name: &str,
    origin: [f64; 3],
) -> (u64, String) {
    let info: FeatureInfo = call_part(
        doc,
        eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "surfacePrimitive",
            "args": {
                "name": name,
                "primitive": "plane",
                "origin": origin,
                "width": 6.0,
                "height": 4.0,
                "degree": 3,
                "spans": 1
            }
        }),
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
fn surfacing_primary_resolves_feature_id_reference_key_and_records_reads() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "PrimaryProvenance");
    let mut eval = PartEvaluationService::new();
    let (p_id, p_key) = add_line_curve(
        &mut doc,
        &mut eval,
        "Profile1",
        [0.0, 0.0, 0.0],
        [0.0, 4.0, 0.0],
    );
    let (r1_id, r1_key) = add_line_curve(
        &mut doc,
        &mut eval,
        "Rail1",
        [0.0, 0.0, 0.0],
        [6.0, 0.0, 0.5],
    );
    let (r2_id, r2_key) = add_line_curve(
        &mut doc,
        &mut eval,
        "Rail2",
        [0.0, 4.0, 0.0],
        [6.0, 4.0, 0.5],
    );

    let rail: FeatureInfo = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "rail",
            "args": {
                "name": "BiRail1",
                "profile": { "featureId": p_id, "referenceKey": p_key },
                "rail1": { "featureId": r1_id, "referenceKey": r1_key },
                "rail2": { "featureId": r2_id, "referenceKey": r2_key }
            }
        }),
    );
    let rail_feat = doc
        .features()
        .get(FeatureId(rail.id))
        .expect("rail feature");
    let reads = rail_feat.reads().keys();
    assert!(reads.contains(&FeatureReadKey::Feature(FeatureId(p_id))));
    assert!(reads.contains(&FeatureReadKey::Feature(FeatureId(r1_id))));
    assert!(reads.contains(&FeatureReadKey::Feature(FeatureId(r2_id))));

    let rail_key = body_key_for_last(&mut doc, &mut eval);
    let offset: FeatureInfo = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "surfaceOffset",
            "args": {
                "name": "Offset1",
                "targetFeatureId": rail.id,
                "targetBodyKey": rail_key,
                "distance": 1.25
            }
        }),
    );
    let off_feat = doc.features().get(FeatureId(offset.id)).expect("offset");
    assert!(
        off_feat
            .reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(rail.id)))
    );
}

#[test]
fn surfacing_in_place_edits_record_reads_and_supersede_consumed_bodies() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Supersession");
    let mut eval = PartEvaluationService::new();
    let (base_id, base_key) = add_plane(&mut doc, &mut eval, "BasePanel", [0.0, 0.0, 0.0]);
    assert_eq!(live_body_count(&mut doc, &mut eval), 1);

    let sculpt: FeatureInfo = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "cvSculpt",
            "args": {
                "name": "CrownSculpt",
                "targetFeatureId": base_id,
                "targetBodyKey": base_key,
                "offsets": [{ "uIndex": 1, "vIndex": 1, "deltaUvn": [0.0, 0.0, 0.5] }]
            }
        }),
    );
    assert_eq!(
        live_body_count(&mut doc, &mut eval),
        1,
        "cvSculpt must supersede base body"
    );
    assert!(
        doc.features()
            .get(FeatureId(sculpt.id))
            .unwrap()
            .reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(base_id)))
    );

    let sculpt_key = body_key_for_last(&mut doc, &mut eval);
    let rebuilt: FeatureInfo = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "rebuildSurface",
            "args": {
                "name": "Rebuild1",
                "targetFeatureId": sculpt.id,
                "targetBodyKey": sculpt_key,
                "uDegree": 3,
                "vDegree": 3,
                "uSpans": 2,
                "vSpans": 2
            }
        }),
    );
    assert_eq!(
        live_body_count(&mut doc, &mut eval),
        1,
        "rebuildSurface must supersede target body"
    );
    assert!(
        doc.features()
            .get(FeatureId(rebuilt.id))
            .unwrap()
            .reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(sculpt.id)))
    );

    let rebuilt_key = body_key_for_last(&mut doc, &mut eval);
    let faired: FeatureInfo = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "fairSurface",
            "args": {
                "name": "Fair1",
                "targetFeatureId": rebuilt.id,
                "targetBodyKey": rebuilt_key,
                "smoothingFactor": 0.4,
                "iterations": 4
            }
        }),
    );
    assert_eq!(
        live_body_count(&mut doc, &mut eval),
        1,
        "fairSurface must supersede target body"
    );

    let fair_key = body_key_for_last(&mut doc, &mut eval);
    let _deformed: FeatureInfo = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "bendDeform",
            "args": {
                "name": "Bend1",
                "targetFeatureId": faired.id,
                "targetBodyKey": fair_key,
                "magnitude": 15.0,
                "axis": 0
            }
        }),
    );
    assert_eq!(
        live_body_count(&mut doc, &mut eval),
        1,
        "bendDeform must supersede target body"
    );

    // Add a second panel and align it to the first: slave body is superseded so total count stays 2.
    let (slave_id, slave_key) = add_plane(&mut doc, &mut eval, "SlavePanel", [6.0, 0.0, 0.0]);
    assert_eq!(live_body_count(&mut doc, &mut eval), 2);
    let list: BodyListResult = call_part(&mut doc, &mut eval, METHOD_BODY_LIST, &json!({}));
    let master_key = list.bodies.unwrap()[0].key.clone();
    let aligned: FeatureInfo = call_part(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "alignSurface",
            "args": {
                "name": "AlignG2",
                "masterBodyKey": master_key,
                "masterEdge": "uMax",
                "slaveFeatureId": slave_id,
                "slaveBodyKey": slave_key,
                "slaveEdge": "uMin",
                "continuity": "g2Curvature"
            }
        }),
    );
    assert_eq!(
        live_body_count(&mut doc, &mut eval),
        2,
        "alignSurface must supersede slave body"
    );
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
    let empty_ref = json!({});
    let err_offset = call_part_err(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "surfaceOffset",
            "args": { "baseSurface": empty_ref, "distance": 1.0 }
        }),
    );
    assert!(
        err_offset.contains("SurfacingEntityRef"),
        "unexpected: {err_offset}"
    );

    let err_cv = call_part_err(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "cvSculpt",
            "args": {
                "baseSurface": empty_ref,
                "offsets": [{ "uIndex": 0, "vIndex": 0, "deltaUvn": [0.0, 0.0, 1.0] }]
            }
        }),
    );
    assert!(
        err_cv.contains("SurfacingEntityRef"),
        "unexpected: {err_cv}"
    );

    let (p1_id, _) = add_plane(&mut doc, &mut eval, "P1", [0.0, 0.0, 0.0]);
    let (_, p2_key) = add_plane(&mut doc, &mut eval, "P2", [8.0, 0.0, 0.0]);
    let err_mismatch = call_part_err(
        &mut doc,
        &mut eval,
        METHOD_FEATURES_ADD,
        &json!({
            "kind": "surfaceOffset",
            "args": { "targetFeatureId": p1_id, "targetBodyKey": p2_key, "distance": 1.0 }
        }),
    );
    assert!(
        err_mismatch.contains("owned by featureId"),
        "unexpected: {err_mismatch}"
    );
}
