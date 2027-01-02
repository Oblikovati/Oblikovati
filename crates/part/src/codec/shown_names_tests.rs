// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{PartCodec, PartDocument, feature::work_geometry::DatumLength};
use oblikovati_foundation::{Document, DocumentId, ReferenceScheme};

fn target(text: &str) -> AttributeTarget {
    let envelope = ReferenceEnvelope {
        scheme: ReferenceScheme::Current,
        context: 0,
        kind: TEXT_TARGET,
        payload: text.as_bytes(),
    };
    AttributeTarget::from_encoded(&envelope.encode_current().unwrap()).unwrap()
}

/// The points A and B have the identities 2 and 3.
fn part_with_marks(marks: &[(&str, bool)]) -> PartDocument {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Old");
    for name in ["A", "B"] {
        let origin = PartFeatureDefinition::Point([DatumLength::Constant(0.0); 3]);
        doc.append_feature(name, origin).unwrap();
    }
    for (text, is_on) in marks {
        let attributes = &mut doc.base_mut().metadata_mut().attributes;
        let value = VariantValue::Boolean(*is_on);
        attributes.put(&target(text), SET, NAME, value).unwrap();
    }
    doc
}

fn reopened(doc: &PartDocument) -> PartDocument {
    PartCodec::load_opd(&PartCodec::save_opd(doc).unwrap()).unwrap()
}

fn shown(doc: &PartDocument) -> Vec<&str> {
    let features = doc.features().features().iter();
    let shown = features.filter(|feature| feature.shows_name());
    shown.map(|feature| feature.name()).collect()
}

#[test]
fn an_old_file_gives_its_mark_to_the_feature_one_time() {
    let opened = reopened(&part_with_marks(&[("point/3", true), ("point/2", false)]));
    assert_eq!(shown(&opened), ["B"]);
    assert!(
        opened
            .base()
            .metadata()
            .attributes
            .find(SET, NAME)
            .is_empty()
    );
    let unmarked = reopened(&part_with_marks(&[]));
    assert_eq!(opened.base().is_dirty(), unmarked.base().is_dirty());
    assert_eq!(shown(&reopened(&opened)), ["B"]);
}

#[test]
fn a_mark_of_a_deleted_feature_does_not_stop_the_file() {
    let opened = reopened(&part_with_marks(&[("point/9", true), ("axis/2", true)]));
    assert_eq!(shown(&opened), ["A"]);
}

#[test]
fn only_a_work_feature_is_a_feature_target() {
    assert_eq!(feature_of(&target("plane/4")), Some(FeatureId(4)));
    for other in ["body/4", "plane/x", "origin"] {
        assert_eq!(feature_of(&target(other)), None, "{other}");
    }
}
