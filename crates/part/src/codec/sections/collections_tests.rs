// SPDX-License-Identifier: GPL-2.0-only
use crate::{codec::PartCodec, document::PartDocument};
use oblikovati_api::{types::Color, wire::BodyCollectionInfo};
use oblikovati_foundation::DocumentId;

#[test]
fn collections_round_trip_through_opd_codec() {
    let mut doc = PartDocument::new(DocumentId::new(1).expect("id"), "CollectionsRoundTrip");
    let expected = vec![
        BodyCollectionInfo {
            id: "c1".to_owned(),
            name: "Primary".to_owned(),
            visible: true,
            color: Some(Box::new(Color {
                r: 220,
                g: 60,
                b: 40,
                ..Default::default()
            })),
            reference_lock: false,
            body_keys: Some(vec!["body:0".to_owned(), "body:1".to_owned()]),
            ..Default::default()
        },
        BodyCollectionInfo {
            id: "c3".to_owned(),
            name: "Hidden Layer".to_owned(),
            visible: false,
            color: None,
            reference_lock: true,
            body_keys: None,
            ..Default::default()
        },
    ];
    doc.mutate_collections(|items| items.extend(expected.clone()));

    let encoded = PartCodec::save_opd(&doc).expect("save_opd");
    let mut restored = PartCodec::load_opd(&encoded).expect("load_opd");

    assert_eq!(restored.collections(), expected.as_slice());
    assert_eq!(restored.allocate_collection_id(), "c4");
}

#[test]
fn empty_collections_omit_section_and_clear_on_reset() {
    let mut doc = PartDocument::new(DocumentId::new(1).expect("id"), "CollectionsEmpty");
    let baseline = PartCodec::save_opd(&doc).expect("save baseline");
    assert!(
        !String::from_utf8_lossy(&baseline).contains("collections"),
        "clean part should not emit collections section"
    );

    doc.mutate_collections(|items| {
        items.push(BodyCollectionInfo {
            id: "c1".to_owned(),
            name: "Layer 1".to_owned(),
            visible: true,
            color: None,
            reference_lock: false,
            body_keys: None,
            ..Default::default()
        });
    });
    let with_layer = PartCodec::save_opd(&doc).expect("save with layer");
    assert!(String::from_utf8_lossy(&with_layer).contains("collections"));

    let mut reopened = PartCodec::load_opd(&with_layer).expect("reopen");
    reopened.mutate_collections(Vec::clear);
    let cleared = PartCodec::save_opd(&reopened).expect("save cleared");
    assert!(
        !String::from_utf8_lossy(&cleared).contains("collections"),
        "clearing all collections should remove collections section"
    );
    let final_doc = PartCodec::load_opd(&cleared).expect("reload cleared");
    assert!(final_doc.collections().is_empty());
}

#[test]
fn a_cleared_color_stays_absent_through_the_file() {
    let mut doc = PartDocument::new(DocumentId::new(1).expect("id"), "ClearedColor");
    let red = Color {
        r: 220,
        ..Default::default()
    };
    let layer = |id: &str| BodyCollectionInfo {
        id: id.to_owned(),
        name: id.to_owned(),
        visible: true,
        color: Some(Box::new(red.clone())),
        reference_lock: false,
        body_keys: Some(vec![format!("body:{id}")]),
        ..Default::default()
    };
    doc.mutate_collections(|items| items.extend([layer("c1"), layer("c2")]));
    let before = doc.collections().to_vec();

    assert!(!doc.clear_collection_color("c9"));
    assert_eq!(doc.collections(), before.as_slice());
    assert!(doc.clear_collection_color("c1"));

    let encoded = PartCodec::save_opd(&doc).expect("save_opd");
    let restored = PartCodec::load_opd(&encoded).expect("load_opd");
    assert!(restored.collection_color_for_body("body:c1").is_none());
    assert!(restored.collection_color_for_body("body:c2").is_some());
}
