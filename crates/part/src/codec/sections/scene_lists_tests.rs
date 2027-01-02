// SPDX-License-Identifier: GPL-2.0-only
//! A file from before the sections existed has the values in attributes.
use super::*;
use crate::{
    codec::PartCodec,
    document::{PartDocument, old_attributes::document_target},
};
use oblikovati_foundation::{Document, DocumentId};

const FOLDER_TEXT: &str = r#"[{"id":"f1","name":"Roof","color":[1,2,3],"members":["c1"]}]"#;
const SET_TEXT: &str = r#"[{"name":"hood","exclusive":true,"members":["0a"]}]"#;
const OLD: [(OldAttribute, &str); 3] = [
    (OLD_LAYER_FOLDERS, FOLDER_TEXT),
    (OLD_SELECTION_SETS, SET_TEXT),
    (OLD_CONSTRUCTION_PLANE, "plane/4"),
];

fn part() -> PartDocument {
    PartDocument::new(DocumentId::new(1).unwrap(), "Old")
}

fn put(doc: &mut PartDocument, old: OldAttribute, text: &str) {
    put_value(doc, old, VariantValue::String(text.into()));
}

fn put_value(doc: &mut PartDocument, old: OldAttribute, value: VariantValue) {
    let attributes = &mut doc.base_mut().metadata_mut().attributes;
    let target = document_target().unwrap();
    attributes.put(&target, old.set, old.name, value).unwrap();
}

fn stored(doc: &PartDocument, old: OldAttribute) -> Option<VariantValue> {
    old.read(&doc.base().metadata().attributes)
}

fn reopened(doc: &PartDocument) -> Result<PartDocument, PackageCodecError> {
    PartCodec::load_opd(&PartCodec::save_opd(doc).unwrap())
}

#[test]
fn an_old_file_gives_its_values_to_the_fields_one_time() {
    let mut old = part();
    for (name, text) in OLD {
        put(&mut old, name, text);
    }
    let categories = OldAttribute {
        name: "categories",
        ..OLD_LAYER_FOLDERS
    };
    put(&mut old, categories, "kept");
    let opened = reopened(&old).unwrap();
    let folder = opened.layer_tree().get("f1").unwrap();
    assert_eq!(
        (folder.name.as_str(), folder.color),
        ("Roof", Some([1, 2, 3]))
    );
    assert!(opened.named_sets().get("hood").unwrap().exclusive);
    assert_eq!(opened.construction_plane(), Some("plane/4"));
    let attributes = &opened.base().metadata().attributes;
    let document = document_target().unwrap();
    assert!(stored(&opened, categories).is_some());
    for (name, _) in OLD {
        assert!(stored(&opened, name).is_none(), "{name:?}");
    }
    assert!(opened.opened_file_notes().is_empty());
    assert!(attributes.set(&document, "oblikovati.selection").is_none());
    let again = reopened(&opened).unwrap();
    assert_eq!(again.layer_folders(), opened.layer_folders());
    assert_eq!(again.selection_sets(), opened.selection_sets());
    assert_eq!(again.construction_plane(), Some("plane/4"));
}

#[test]
fn a_field_wins_against_an_attribute() {
    let mut doc = part();
    doc.set_construction_plane(Some("origin/plane/xz"));
    put(&mut doc, OLD_CONSTRUCTION_PLANE, "plane/4");
    let opened = reopened(&doc).unwrap();
    assert_eq!(opened.construction_plane(), Some("origin/plane/xz"));
    assert!(stored(&opened, OLD_CONSTRUCTION_PLANE).is_none());
}

/// The user must not lose the part because of a layer folder.
#[test]
fn a_damaged_text_leaves_its_value_empty_and_stays_in_the_file() {
    let mut damaged = part();
    put(&mut damaged, OLD_LAYER_FOLDERS, "[{broken");
    put(&mut damaged, OLD_SELECTION_SETS, SET_TEXT);
    put_value(
        &mut damaged,
        OLD_CONSTRUCTION_PLANE,
        VariantValue::Integer(4),
    );
    let mut opened = reopened(&damaged).unwrap();
    for _ in 0..2 {
        assert!(opened.layer_folders().is_empty());
        assert_eq!(opened.selection_sets().len(), 1, "a good value is read");
        assert_eq!(opened.construction_plane(), None);
        let notes = opened.opened_file_notes().iter();
        let notes: Vec<String> = notes.map(OpenedFileNote::message).collect();
        assert_eq!(notes.len(), 2, "{notes:?}");
        assert!(notes[0].contains("layer folders") && notes[0].contains("[{broken"));
        assert!(notes[1].contains("construction plane") && notes[1].contains("Integer(4)"));
        opened = reopened(&opened).unwrap();
    }
}

#[test]
fn a_change_of_the_value_takes_its_damaged_text_away() {
    let mut damaged = part();
    for (name, _) in OLD {
        put_value(&mut damaged, name, VariantValue::Integer(4));
    }
    let mut opened = reopened(&damaged).unwrap();
    opened.change_layer_tree(|_| ());
    assert!(stored(&opened, OLD_LAYER_FOLDERS).is_some(), "no change");
    opened
        .change_layer_tree(|folders| folders.create("Roof", &[]))
        .unwrap();
    assert!(stored(&opened, OLD_LAYER_FOLDERS).is_none());
    assert!(stored(&opened, OLD_SELECTION_SETS).is_some());
    opened.set_construction_plane(Some("plane/4"));
    assert!(stored(&opened, OLD_CONSTRUCTION_PLANE).is_none());
    let again = reopened(&opened).unwrap();
    assert_eq!(again.opened_file_notes().len(), 1);
    assert_eq!(again.layer_folders().len(), 1);
}

#[test]
fn a_part_without_values_has_no_section() {
    let mut doc = part();
    doc.set_construction_plane(Some("plane/4"));
    let generation = doc.generation();
    doc.set_construction_plane(Some("plane/4"));
    assert_eq!(doc.generation(), generation, "no change");
    let mut doc = reopened(&doc).unwrap();
    doc.set_construction_plane(None);
    let text = String::from_utf8(PartCodec::save_opd(&doc).unwrap()).unwrap();
    for name in [FOLDERS, SETS, PLANE] {
        assert!(!text.contains(name), "{name}");
    }
}
