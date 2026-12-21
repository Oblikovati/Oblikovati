// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for canonical `featureargs` wire DTO decoding helpers.

use super::*;
use oblikovati_api::wire::featureargs;
use serde_json::json;

#[test]
fn decode_wire_ref_decodes_hex_base64_and_rejects_empty() {
    assert_eq!(
        decode_wire_ref("deadbeef", "faceRefs").unwrap(),
        vec![0xde, 0xad, 0xbe, 0xef]
    );
    let b64 = STANDARD.encode([1u8, 2, 3, 4]);
    assert_eq!(decode_wire_ref(&b64, "faceRefs").unwrap(), vec![1, 2, 3, 4]);
    assert!(decode_wire_ref("   ", "faceRefs").is_err());
}

#[test]
fn deserialize_dto_accepts_canonical_solid_modify_payloads() {
    let comb: featureargs::Combine = deserialize_dto(
        &json!({"targetIndex": 0, "toolIndices": [1, 2], "operation": "cut", "keepToolBodies": true}),
        featureargs::KIND_COMBINE,
    )
    .unwrap();
    assert_eq!(comb.target_index, 0);
    assert_eq!(comb.tool_indices, Some(vec![1, 2]));
    assert!(comb.keep_tool_bodies);

    let draft: featureargs::Draft = deserialize_dto(
        &json!({"faceRefs": ["0a0b"], "angle": "7 deg", "neutralPlane": "origin/plane/xy"}),
        featureargs::KIND_DRAFT,
    )
    .unwrap();
    assert_eq!(draft.angle, "7 deg");
    assert_eq!(draft.neutral_plane, "origin/plane/xy");
}

#[test]
fn parse_thin_feature_value_rejects_non_string_fields() {
    let doc = PartDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "Test");
    let err = parse_thin_feature_value(&doc, &json!({"thinThickness": 2.0})).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("thinThickness") && msg.contains("2.0"),
        "expected error naming thinThickness and 2.0, got: {msg}"
    );

    let err_t2 = parse_thin_feature_value(
        &doc,
        &json!({"thinThickness": "2 mm", "thinDirection": "two-sides", "thinThickness2": 3.5}),
    )
    .unwrap_err();
    let msg_t2 = err_t2.to_string();
    assert!(
        msg_t2.contains("thinThickness2") && msg_t2.contains("3.5"),
        "expected error naming thinThickness2 and 3.5, got: {msg_t2}"
    );

    let err_dir = parse_thin_feature_value(
        &doc,
        &json!({"thinThickness": "2 mm", "thinDirection": true}),
    )
    .unwrap_err();
    let msg_dir = err_dir.to_string();
    assert!(
        msg_dir.contains("thinDirection") && msg_dir.contains("true"),
        "expected error naming thinDirection and true, got: {msg_dir}"
    );
}

#[test]
fn resolve_body_selector_rejects_missing_feature_id_without_slot_fallback() {
    use crate::features::wire_surfacing_subd::wire_add_freeform_box;
    let id = oblikovati_foundation::DocumentId::new(2).unwrap();
    let (mut doc, mut eval) = (
        PartDocument::new(id, "BodySel"),
        PartEvaluationService::new(),
    );
    let (name, def) =
        wire_add_freeform_box(&mut doc, &mut eval, &json!({"sizeX": "2 cm"})).unwrap();
    let box_id = doc.append_feature(&name, def).unwrap();
    let evaluated = eval.evaluate(&mut doc).unwrap();
    for bad in [format!("body:{}", box_id.0 + 99), "body:0".into()] {
        let err = resolve_body_selector(&evaluated, &bad, "bodies")
            .unwrap_err()
            .to_string();
        assert!(err.contains(&bad), "expected {bad} in {err}");
    }
}

#[test]
fn format_plane_ref_and_plane_ref_roundtrip_face_and_go_prism_face() {
    use crate::feature::work_plane::WorkPlaneFaceReference;
    use crate::features::wire_helpers::plane_ref;
    use crate::identity::{DocumentGuid, SemanticReferenceName};
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let key = SemanticReferenceName::new(doc, 7, 1, "extrude", "face", &[2])
        .unwrap()
        .encode()
        .unwrap();
    let face = WorkPlaneFaceReference::new(key).unwrap();
    for expected in [
        WorkPlaneReference::Face(face.clone()),
        WorkPlaneReference::GoPrismFace(face),
    ] {
        let token = format_plane_ref(&expected);
        assert!(
            token.starts_with("face:") || token.starts_with("go-prism-face:"),
            "unexpected token {token}"
        );
        assert_eq!(plane_ref(&token).unwrap(), expected);
    }
}
