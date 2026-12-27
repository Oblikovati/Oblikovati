// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::{FeatureId, sketch_prism::PrismBoolean};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;

fn doc_with_rect_sketch() -> (PartDocument, PartEvaluationService, DocumentSketchId) {
    let mut doc = PartDocument::new(DocumentId::new(3857).unwrap(), "ExtrudeJoinTests");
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
    let sk_id = doc.add_sketch("Sketch1", SketchPlane::xy(), sk).unwrap();
    (doc, PartEvaluationService::new(), sk_id)
}

fn append_base_solid(doc: &mut PartDocument, sk_id: DocumentSketchId) -> FeatureId {
    let profiles = doc
        .discover_sketch_profiles(sk_id, crate::eval::default_part_policy())
        .unwrap();
    let def =
        PartFeatureDefinition::extrude_new_body(sk_id, profiles[0].selection(), 4.0, 0.0).unwrap();
    doc.append_feature("BaseBox", def).unwrap()
}

#[test]
fn an_api_join_without_a_solid_is_refused() {
    let (mut doc, mut eval, sk_id) = doc_with_rect_sketch();
    let sketch = doc.sketches().wire_index(sk_id).unwrap();
    let payload = json!({
        "sketchIndex": sketch,
        "distance": "10 mm",
        "operation": "join",
    });
    let error = wire_add(&mut doc, &mut eval, &payload).unwrap_err();
    assert!(error.to_string().contains("0 solid bodies"), "{error}");
}

#[test]
fn join_on_existing_solid_targets_that_solid() {
    let (mut doc, mut eval, sk_id) = doc_with_rect_sketch();
    let sketch = doc.sketches().wire_index(sk_id).unwrap();
    let base_id = append_base_solid(&mut doc, sk_id);
    let expected_key = eval
        .evaluate(&mut doc)
        .unwrap()
        .body_reference_key(base_id)
        .unwrap();
    let payload = json!({
        "sketchIndex": sketch,
        "distance": "5 mm",
        "operation": "join",
    });
    let (_, def) = wire_add(&mut doc, &mut eval, &payload).expect("existing solid Join succeeds");
    let PartFeatureDefinition::SketchPrism(prism) = def else {
        panic!("expected SketchPrism definition");
    };
    let target = prism
        .boolean_target()
        .expect("implicit Join on part with existing solid must attach Join target");
    assert_eq!(target.operation(), PrismBoolean::Join);
    assert_eq!(target.key(), expected_key.as_slice());
}

#[test]
fn explicit_invalid_body_key_or_feature_returns_error_not_new_body() {
    let (mut doc, mut eval, sk_id) = doc_with_rect_sketch();
    let sketch = doc.sketches().wire_index(sk_id).unwrap();
    let invalid_cases = [
        json!({ "sketchIndex": sketch, "distance": "10 mm", "operation": "join", "bodyKey": "!!!not-base64" }),
        json!({ "sketchIndex": sketch, "distance": "10 mm", "operation": "join", "bodyKey": 12345 }),
        json!({ "sketchIndex": sketch, "distance": "10 mm", "operation": "join", "bodyKey": "AAAA" }),
        json!({ "sketchIndex": sketch, "distance": "10 mm", "operation": "join", "bodyFeature": 999 }),
        json!({ "sketchIndex": sketch, "distance": "10 mm", "operation": "join", "bodyFeature": "bad" }),
    ];
    for payload in invalid_cases {
        assert!(
            wire_add(&mut doc, &mut eval, &payload).is_err(),
            "explicit invalid target must return Err instead of degrading to NewBody: {payload}"
        );
    }
}

#[test]
fn explicit_invalid_body_key_or_feature_also_fails_when_solid_exists() {
    let (mut doc, mut eval, sk_id) = doc_with_rect_sketch();
    let sketch = doc.sketches().wire_index(sk_id).unwrap();
    append_base_solid(&mut doc, sk_id);
    let invalid_cases = [
        json!({ "sketchIndex": sketch, "distance": "10 mm", "operation": "join", "bodyKey": "!!!not-base64" }),
        json!({ "sketchIndex": sketch, "distance": "10 mm", "operation": "join", "bodyKey": 12345 }),
        json!({ "sketchIndex": sketch, "distance": "10 mm", "operation": "join", "bodyFeature": 999 }),
        json!({ "sketchIndex": sketch, "distance": "10 mm", "operation": "join", "bodyFeature": "bad" }),
    ];
    for payload in invalid_cases {
        assert!(
            wire_add(&mut doc, &mut eval, &payload).is_err(),
            "explicit invalid target must not silently fall back to existing solid: {payload}"
        );
    }
    let bad_key = wire_add(
        &mut doc,
        &mut eval,
        &json!({ "sketchIndex": sketch, "distance": "10 mm", "operation": "join", "bodyKey": 12345 }),
    )
    .expect_err("non-string bodyKey must fail");
    assert!(bad_key.to_string().contains("12345"), "err={bad_key}");
    let bad_feat = wire_add(
        &mut doc,
        &mut eval,
        &json!({ "sketchIndex": sketch, "distance": "10 mm", "operation": "join", "bodyFeature": "bad" }),
    )
    .expect_err("non-integer bodyFeature must fail");
    assert!(bad_feat.to_string().contains("\"bad\""), "err={bad_feat}");
}
