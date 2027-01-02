// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::{part::PartFeatureDefinition, work_geometry::DatumLength};
use oblikovati_foundation::DocumentId;

fn part_with_point() -> (PartDocument, FeatureId) {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Names");
    let origin = PartFeatureDefinition::Point([DatumLength::Constant(0.0); 3]);
    let id = doc.append_feature("Corner", origin).unwrap();
    (doc, id)
}

#[test]
fn the_shown_name_is_a_change_of_the_document() {
    let (mut doc, id) = part_with_point();
    let before = doc.generation();
    doc.set_datum_name_shown(id, true).unwrap();
    assert!(doc.features().get(id).unwrap().shows_name());
    assert_ne!(doc.generation(), before);
    assert!(doc.set_datum_name_shown(FeatureId(77), true).is_err());
}

#[test]
fn a_new_feature_does_not_take_the_name_of_another_one() {
    let (doc, _) = part_with_point();
    let error = doc.require_new_feature_name("Corner").unwrap_err();
    assert!(error.to_string().contains("Corner"), "{error}");
    doc.require_new_feature_name("Edge").unwrap();
}
