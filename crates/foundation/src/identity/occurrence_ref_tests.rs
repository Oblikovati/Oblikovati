// SPDX-License-Identifier: GPL-2.0-only

use super::*;

fn guid(text: &str) -> DocumentGuid {
    text.parse().unwrap()
}

#[test]
fn round_trips_occurrence_reference_and_nested_path() {
    let root = guid("11111111-2222-3333-4444-555555555555");
    let sub = guid("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee");
    let first = OccurrenceReference::new(root, 2).unwrap();
    let second = OccurrenceReference::new(sub, 5).unwrap();
    assert_eq!(
        first.to_string(),
        "occurrence/v1/11111111-2222-3333-4444-555555555555/2"
    );
    assert_eq!(
        OccurrenceReference::parse_for_document(&first.to_string(), root).unwrap(),
        2
    );
    let path = OccurrencePath::new(vec![first, second]).unwrap();
    let encoded = path.to_strings();
    assert_eq!(OccurrencePath::parse(&encoded).unwrap(), path);
    assert_eq!(path.root_document(), root);
    assert_eq!(path.leaf(), second);
}

#[test]
fn rejects_empty_malformed_unqualified_and_wrong_document_references() {
    let root = guid("11111111-2222-3333-4444-555555555555");
    let other = guid("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee");
    let foreign = OccurrenceReference::new(other, 1).unwrap().to_string();
    assert!(OccurrenceReference::parse_for_document(&foreign, root).is_err());
    assert!(OccurrenceReference::new(root, 0).is_err());
    assert!(OccurrencePath::new(vec![]).is_err());
    for bad in [
        "",
        "Part1:1",
        "occurrence/v1/",
        "occurrence/v1/not-a-guid/1",
        "occurrence/v1/11111111222233334444555555555555/1",
        "occurrence/v1/11111111-2222-3333-4444-555555555555/0",
        "occurrence/v1/11111111-2222-3333-4444-555555555555/01",
        "occurrence/v1/11111111-2222-3333-4444-555555555555/+1",
        "occurrence/v1/11111111-2222-3333-4444-555555555555/1/extra",
        "occurrence/v1/AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE/1",
    ] {
        assert!(
            OccurrenceReference::parse_for_document(bad, root).is_err(),
            "{bad}"
        );
    }
}
