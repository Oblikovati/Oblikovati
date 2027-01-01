// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{PartDocument, sketch::SketchPlane};
use oblikovati_foundation::DocumentId;

fn two_planes() -> (PartDocument, [FeatureId; 2]) {
    let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    let plane = || PartFeatureDefinition::Fixed(SketchPlane::xy());
    let ids = ["First", "Second"].map(|name| part.append_feature(name, plane()).unwrap());
    (part, ids)
}

#[test]
fn only_a_feature_with_another_name_is_renamed() {
    let (old, [_, second]) = two_planes();
    let mut new = old.clone();
    assert!(RenamedFeatures::between(old.features(), new.features()).is_empty());
    new.rename_feature(second, "Table").unwrap();
    let renamed = RenamedFeatures::between(old.features(), new.features());
    assert_eq!(renamed.ids, [second].into());
    assert_eq!(renamed.names, ["Second", "Table"].into());
}

#[test]
fn a_plane_without_a_source_does_not_read_a_name() {
    let (old, [first, _]) = two_planes();
    let mut new = old.clone();
    new.rename_feature(first, "Base").unwrap();
    let renamed = RenamedFeatures::between(old.features(), new.features());
    let snapshot = new.to_eval_snapshot();
    for feature in new.features().features() {
        assert!(!renamed.can_change(&snapshot, feature));
    }
}
