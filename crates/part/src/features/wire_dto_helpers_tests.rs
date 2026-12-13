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
