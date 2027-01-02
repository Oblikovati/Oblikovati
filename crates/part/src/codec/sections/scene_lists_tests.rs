// SPDX-License-Identifier: GPL-2.0-only
//! A file from before the sections existed has the values in attributes.
use super::*;
use crate::{codec::PartCodec, document::PartDocument};
use oblikovati_foundation::{Document, DocumentId};

const FOLDER_TEXT: &str = r#"[{"id":"f1","name":"Roof","color":[1,2,3],"members":["c1"]}]"#;
const SET_TEXT: &str = r#"[{"name":"hood","exclusive":true,"members":["0a"]}]"#;
const OLD: [(AttributeName, &str); 3] = [
    (["oblikovati.layers", "folders"], FOLDER_TEXT),
    (["oblikovati.selection", "sets"], SET_TEXT),
    (["oblikovati.view", "constructionPlane"], "plane/4"),
];

fn part() -> PartDocument {
    PartDocument::new(DocumentId::new(1).unwrap(), "Old")
}

fn put(doc: &mut PartDocument, [set, name]: AttributeName, text: &str) {
    let attributes = &mut doc.base_mut().metadata_mut().attributes;
    let value = VariantValue::String(text.into());
    let target = document_target().unwrap();
    attributes.put(&target, set, name, value).unwrap();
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
    put(&mut old, ["oblikovati.layers", "categories"], "kept");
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
    assert!(
        attributes
            .get(&document, "oblikovati.layers", "categories")
            .is_some()
    );
    for ([set, name], _) in OLD {
        assert!(
            attributes.get(&document, set, name).is_none(),
            "{set}/{name}"
        );
    }
    assert!(attributes.set(&document, "oblikovati.selection").is_none());
    let again = reopened(&opened).unwrap();
    assert_eq!(again.layer_folders(), opened.layer_folders());
    assert_eq!(again.selection_sets(), opened.selection_sets());
    assert_eq!(again.construction_plane(), Some("plane/4"));
}

#[test]
fn a_field_wins_against_an_attribute_and_a_damaged_text_is_refused() {
    let mut doc = part();
    doc.set_construction_plane(Some("origin/plane/xz"));
    put(&mut doc, OLD[2].0, "plane/4");
    let opened = reopened(&doc).unwrap();
    assert_eq!(opened.construction_plane(), Some("origin/plane/xz"));
    for (name, _) in &OLD[..2] {
        let mut damaged = part();
        put(&mut damaged, *name, "{}");
        let cause = reopened(&damaged).unwrap_err().to_string();
        assert!(cause.contains("expected its saved form"), "{cause}");
    }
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
