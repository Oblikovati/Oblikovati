// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for document and entity attribute YAML persistence (#4441).

use super::{read_document_attributes, write_document_attributes};
use crate::RawDocumentPackage;
use oblikovati_api::{json::Bytes, types::VariantValue};
use oblikovati_foundation::{
    AttributeTarget, DocumentAttributes, DocumentKind, ReferenceEnvelope, ReferenceScheme,
};

fn target(kind: u32, payload: &[u8]) -> AttributeTarget {
    let env = ReferenceEnvelope {
        context: 1,
        scheme: ReferenceScheme::Semantic,
        kind,
        payload,
    }
    .encode_current()
    .unwrap();
    AttributeTarget::from_encoded(&env).unwrap()
}

#[test]
fn round_trips_all_value_types_and_targets_and_clears_when_empty() {
    let doc_target = target(0, b"root");
    let face_target = target(1, b"f1");
    let mut attrs = DocumentAttributes::default();
    attrs
        .put(&doc_target, "probe", "flag", VariantValue::Boolean(true))
        .unwrap();
    attrs
        .put(&doc_target, "probe", "count", VariantValue::Integer(-42))
        .unwrap();
    attrs
        .put(&doc_target, "probe", "ratio", VariantValue::Double(3.25))
        .unwrap();
    attrs
        .put(
            &doc_target,
            "probe",
            "note",
            VariantValue::String("hello".into()),
        )
        .unwrap();
    attrs
        .put(
            &face_target,
            "addin",
            "blob",
            VariantValue::Bytes(Bytes(Some(vec![1, 2, 3]))),
        )
        .unwrap();
    attrs.ensure_set(&face_target, "empty").unwrap();

    let mut pkg = RawDocumentPackage::empty(DocumentKind::Part, "probe");
    write_document_attributes(pkg.root_mut(), &attrs).unwrap();
    let restored = read_document_attributes(&pkg).unwrap();
    assert!(attrs.same_recipe(&restored), "{restored:?}");

    write_document_attributes(pkg.root_mut(), &DocumentAttributes::default()).unwrap();
    assert!(pkg.root().get("attributes").is_none());
    assert_eq!(
        read_document_attributes(&pkg).unwrap(),
        DocumentAttributes::default()
    );
}
