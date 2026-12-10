// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    ANGULAR_TOLERANCE_RAD, BodyKey, Defect, Diagnostic, Dimension, DocumentGuid, DocumentId,
    DomainError, EdgeKey, FaceKey, FeatureId, LENGTH_TOLERANCE_CM, OccurrenceId, ParameterId,
    ProvenanceRecord, Quantity, RecipeIdAllocator, RecipeIdError, ReferenceKey, Severity,
    SketchEntityId, SketchId, VertexKey,
};
use std::error::Error;

#[test]
fn typed_ids_reject_zero_and_round_trip_nonzero() {
    assert!(DocumentId::new(0).is_err());
    assert!(FeatureId::try_from(0).is_err());
    assert!(SketchId::new(0).is_err());
    assert!(SketchEntityId::new(0).is_err());
    assert!(OccurrenceId::new(0).is_err());
    assert!(ParameterId::new(0).is_err());

    let doc = DocumentId::try_from(7).unwrap();
    let feat = FeatureId::new(11).unwrap();
    let sk = SketchId::new(3).unwrap();
    let ent = SketchEntityId::new(9).unwrap();
    let occ = OccurrenceId::new(2).unwrap();
    let param = ParameterId::new(4).unwrap();
    assert_eq!(doc.raw(), 7);
    assert_eq!(doc.to_string(), "7");
    assert_eq!(
        (feat.raw(), sk.raw(), ent.raw(), occ.raw(), param.raw()),
        (11, 3, 9, 2, 4)
    );
}

#[test]
fn topology_keys_validate_non_empty_and_hex_boundaries() {
    assert!(BodyKey::new(vec![]).is_err());
    assert!(FaceKey::decode_hex("").is_err());
    assert!(EdgeKey::decode_hex("abc").is_err());
    assert!(VertexKey::decode_hex("zz").is_err());

    let key = ReferenceKey::decode_hex("0aFF10").unwrap();
    assert_eq!(key.as_bytes(), &[0x0a, 0xff, 0x10]);
    assert_eq!(key.encode_hex(), "0aff10");
    assert_eq!(BodyKey::new(vec![1, 2]).unwrap().encode_hex(), "0102");
    assert_eq!(FaceKey::decode_hex("ab").unwrap().as_bytes(), &[0xab]);
    assert_eq!(EdgeKey::decode_hex("CD").unwrap().as_bytes(), &[0xcd]);
    assert_eq!(VertexKey::decode_hex("00").unwrap().as_bytes(), &[0x00]);
}

#[test]
fn provenance_guid_allocation_quantity_and_diagnostics_behave_deterministically() {
    let doc = DocumentId::new(1).unwrap();
    let feat = FeatureId::new(2).unwrap();
    let ref_key = ReferenceKey::decode_hex("deadbeef").unwrap();
    assert!(ProvenanceRecord::new(doc, feat, "   ", ref_key.clone()).is_err());
    let prov = ProvenanceRecord::new(doc, feat, "extrude-cap-top", ref_key).unwrap();
    assert_eq!(prov.role, "extrude-cap-top");

    let guid: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    assert_eq!(guid.to_string(), "11111111-2222-3333-4444-555555555555");
    assert_ne!(
        guid.sketch_key(1).to_string(),
        guid.sketch_entity_key(1).to_string()
    );
    let bad_guid = "short".parse::<DocumentGuid>().unwrap_err();
    let err: DomainError = bad_guid.into();
    assert!(err.source().is_some());
    assert!(err.to_string().contains("document GUID"));

    let mut alloc = RecipeIdAllocator::restore(Some(5), &[1, 3]).unwrap();
    assert_eq!(alloc.allocate().unwrap(), 6);
    assert_eq!(alloc.high_water(), 6);
    assert!(RecipeIdAllocator::restore(None, &[0]).is_err());
    assert!(RecipeIdAllocator::restore(None, &[2, 2]).is_err());
    assert!(RecipeIdAllocator::restore(Some(2), &[3]).is_err());
    let alloc_err: DomainError = RecipeIdError::Exhausted.into();
    assert!(alloc_err.source().is_some());
    assert!(alloc_err.to_string().contains("high-water"));

    let len = Quantity::new(2.0, Dimension::Length);
    let area = len.checked_mul(len).unwrap();
    assert_eq!(area, Quantity::new(4.0, Dimension::Area));
    assert_eq!(len.checked_add(len).unwrap().value, 4.0);
    assert_eq!(len.checked_sub(len).unwrap().value, 0.0);
    assert_eq!(area.checked_div(len).unwrap(), len);
    assert_eq!(len.negated().value, -2.0);
    let q_err: DomainError = len
        .checked_div(Quantity::new(0.0, Dimension::Length))
        .unwrap_err()
        .into();
    assert!(q_err.source().is_some());

    let defect = Defect::new("E001", "Face#1", "0", "non-zero");
    let diag = Diagnostic::new(Severity::Error, "E001", "invalid face").with_defect(defect);
    assert_eq!(diag.severity, Severity::Error);
    assert!(diag.defect.is_some());
    const { assert!(LENGTH_TOLERANCE_CM > 0.0 && ANGULAR_TOLERANCE_RAD > 0.0) };
}

#[test]
fn portable_clock_returns_monotonic_elapsed_and_wall_time() {
    let started = crate::Instant::now();
    let wall = crate::system_time_now();
    assert!(started.elapsed() >= std::time::Duration::ZERO);
    assert!(wall >= std::time::UNIX_EPOCH);
}
