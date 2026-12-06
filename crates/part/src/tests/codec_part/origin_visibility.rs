// SPDX-License-Identifier: GPL-2.0-only
use crate::tests::harness::oblikovati_model::origin_visibility::{OriginItem, OriginVisibility};
use crate::tests::harness::oblikovati_persistence::package::DocumentPackage;

#[test]
fn origin_visibility_round_trips_without_losing_other_sections() {
    let source =
        DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\ndisplayName: Example\n")
            .unwrap();
    let mut expected = OriginVisibility::default();
    assert_eq!(source.restore_origin_visibility().unwrap(), expected);
    expected.set(OriginItem::XyPlane, true);
    expected.set(OriginItem::XAxis, true);
    let saved = source.with_origin_visibility(&expected).unwrap();
    let reopened = DocumentPackage::decode(&saved.encode().unwrap()).unwrap();
    assert_eq!(reopened.restore_origin_visibility().unwrap(), expected);
    assert_eq!(reopened.manifest().display_name, "Example");
    assert!(
        !source
            .restore_origin_visibility()
            .unwrap()
            .is_visible(OriginItem::XyPlane)
    );
}

#[test]
fn invalid_origin_items_and_values_are_refused() {
    for section in ["bad: true", "xyPlane: 3", "xyPlane: null"] {
        let yaml = format!("schemaVersion: 2\ndocumentType: 1\noriginVisibility:\n  {section}\n");
        let package = DocumentPackage::decode(yaml.as_bytes()).unwrap();
        assert!(package.restore_origin_visibility().is_err(), "{section}");
    }
}

#[test]
fn null_section_is_empty_and_duplicate_items_are_rejected() {
    let null =
        DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\noriginVisibility: null\n")
            .unwrap();
    assert_eq!(
        null.restore_origin_visibility().unwrap(),
        OriginVisibility::default()
    );
    let duplicate = b"schemaVersion: 2\ndocumentType: 1\noriginVisibility:\n  xyPlane: true\n  xyPlane: false\n";
    assert!(DocumentPackage::decode(duplicate).is_err());
}

#[test]
fn go_saved_origin_visibility_round_trips_in_rust() {
    let bytes = include_bytes!("fixtures/go-origin-visibility.obk");
    let package = DocumentPackage::decode(bytes).unwrap();
    let state = package.restore_origin_visibility().unwrap();
    for item in [
        OriginItem::YzPlane,
        OriginItem::XyPlane,
        OriginItem::YAxis,
        OriginItem::CenterPoint,
    ] {
        assert!(state.is_visible(item), "{item:?}");
    }
    for item in [OriginItem::XzPlane, OriginItem::XAxis, OriginItem::ZAxis] {
        assert!(!state.is_visible(item), "{item:?}");
    }
    let encoded = package
        .with_origin_visibility(&state)
        .unwrap()
        .encode()
        .unwrap();
    assert_eq!(
        DocumentPackage::decode(&encoded)
            .unwrap()
            .restore_origin_visibility()
            .unwrap(),
        state
    );
}
