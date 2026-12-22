// SPDX-License-Identifier: GPL-2.0-only
use crate::{
    DatumFeatureId, DatumReference, DocumentGuid, DocumentSketchId, SketchConstraintId,
    SketchLocalEntityId,
};

fn sample_guid(text: &str) -> DocumentGuid {
    text.parse().unwrap()
}

#[test]
fn round_trips_canonical_v2_reference() {
    let doc = sample_guid("11111111-2222-3333-4444-555555555555");
    let reference = DatumReference::new(doc, DatumFeatureId(7)).unwrap();
    let encoded = reference.to_string();
    assert_eq!(encoded, "datum/v2/11111111-2222-3333-4444-555555555555/7");
    assert_eq!(DatumReference::parse(&encoded).unwrap(), reference);
    assert_eq!(
        DatumReference::parse_for_document(&encoded, doc).unwrap(),
        DatumFeatureId(7)
    );
}

#[test]
fn rejects_unqualified_wrong_document_and_malformed_inputs() {
    let doc_a = sample_guid("11111111-2222-3333-4444-555555555555");
    let doc_b = sample_guid("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee");
    let ref_a = DatumReference::new(doc_a, DatumFeatureId(1))
        .unwrap()
        .to_string();
    assert!(DatumReference::parse_for_document(&ref_a, doc_b).is_err());
    assert!(DatumReference::parse_for_document("datum/v1/1", doc_a).is_err());
    for bad in [
        "",
        "datum/v2/",
        "datum/v2/not-a-guid/1",
        "datum/v2/11111111222233334444555555555555/1",
        "datum/v2/11111111-2222-3333-4444-555555555555/0",
        "datum/v2/11111111-2222-3333-4444-555555555555/01",
        "datum/v2/11111111-2222-3333-4444-555555555555/+1",
        "datum/v2/11111111-2222-3333-4444-555555555555/1/extra",
        "datum/v2/AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE/1",
    ] {
        assert!(
            DatumReference::parse_for_document(bad, doc_a).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn sketch_local_ids_preserve_debug_and_ordering() {
    assert_eq!(
        format!("{:?}", SketchLocalEntityId(42)),
        "SketchEntityId(42)"
    );
    assert!(DocumentSketchId(1) < DocumentSketchId(2));
    assert!(SketchConstraintId(3) < SketchConstraintId(4));
}
