// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::DocumentKind;

fn package(kind: &str, value: &str) -> RawDocumentPackage {
    let record = format!("[{{set: Custom, name: Code, type: {kind}, value: {value:?}}}]");
    let model = Mapping::from_iter([(
        Value::from("properties"),
        serde_yaml_ng::from_str(&record).unwrap(),
    )]);
    let package = RawDocumentPackage::empty(DocumentKind::Drawing, "Sheet");
    package.with_section("model", model.into())
}

#[test]
fn a_removed_property_does_not_come_back() {
    let mut package = package("integer", "7");
    let read = read_document_properties(&package).unwrap();
    assert_ne!(read, DocumentProperties::default());
    write_document_properties(package.root_mut(), &read).unwrap();
    assert_eq!(read_document_properties(&package).unwrap(), read);
    write_document_properties(package.root_mut(), &DocumentProperties::default()).unwrap();
    let read = read_document_properties(&package).unwrap();
    assert_eq!(read, DocumentProperties::default());
}

#[test]
fn a_wrong_value_names_the_property_and_the_types() {
    for (kind, value) in [("integer", "seven"), ("length", "7"), ("double", "inf")] {
        let refused = read_document_properties(&package(kind, value)).unwrap_err();
        assert!(refused.0.contains("Custom/Code"), "{refused}");
        assert!(
            refused.0.contains(value) && refused.0.contains(kind),
            "{refused}"
        );
    }
}
