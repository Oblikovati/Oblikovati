// SPDX-License-Identifier: GPL-2.0-only
//! Persistence round-trip and validation tests for Part Author Export Objects (#3918).
use oblikovati_persistence::package::DocumentPackage;
use std::collections::BTreeMap;

fn base_package() -> DocumentPackage {
    DocumentPackage::decode(
        b"schemaVersion: 2\ndocumentType: 1\nmodel: {future: [keep]}\ndisplaySettings: {grid: true}\n",
    )
    .unwrap()
}

#[test]
fn export_objects_round_trip_and_preserve_untouched_packages() {
    let original = base_package();
    let empty = original.restore_export_objects().unwrap();
    assert!(empty.is_empty());
    assert_eq!(original.with_export_objects(&empty).unwrap(), original);

    let mut states = BTreeMap::new();
    states.insert("solid:0102".into(), false);
    states.insert("imate:7".into(), true);

    let captured = original.with_export_objects(&states).unwrap();
    assert_eq!(captured.restore_export_objects().unwrap(), states);
    assert_eq!(
        captured.section_yaml("displaySettings").unwrap(),
        original.section_yaml("displaySettings").unwrap()
    );

    let encoded = captured.encode().unwrap();
    let reopened = DocumentPackage::decode(&encoded).unwrap();
    assert_eq!(reopened.restore_export_objects().unwrap(), states);

    let cleared = reopened.with_export_objects(&BTreeMap::new()).unwrap();
    assert!(cleared.restore_export_objects().unwrap().is_empty());
}

#[test]
fn malformed_export_objects_section_is_rejected_without_mutation() {
    assert!(
        DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\nexportObjects: [invalid]\n",)
            .is_err()
    );
    for yaml in [
        "schemaVersion: 2\ndocumentType: 1\nexportObjects: {\"solid:01\": \"yes\"}\n",
        "schemaVersion: 2\ndocumentType: 1\nexportObjects: {\"\": true}\n",
    ] {
        let package = DocumentPackage::decode(yaml.as_bytes()).unwrap();
        let before = package.encode().unwrap();
        assert!(package.restore_export_objects().is_err());
        assert!(package.with_export_objects(&BTreeMap::new()).is_err());
        assert_eq!(package.encode().unwrap(), before);
    }
}
