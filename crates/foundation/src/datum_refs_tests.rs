// SPDX-License-Identifier: GPL-2.0-only
//! Read footprints, face references, and shared error causes.
use crate::{
    DatumFeatureId, DocumentGuid, FeatureReadFootprint, FeatureReadKey, RecipeIdError,
    SemanticReferenceName, SharedCause, SketchLocalEntityId, WorkPlaneFaceReference,
};
use std::collections::BTreeSet;

fn key(kind: u32) -> Vec<u8> {
    let document: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let name = SemanticReferenceName::new(document, 12, kind, "sketch-prism", "side", &[3]);
    name.unwrap().encode().unwrap()
}

#[test]
fn a_footprint_is_affected_by_a_shared_key_or_when_its_reads_are_unknown() {
    let feature = FeatureReadKey::Feature(DatumFeatureId(4));
    let reads = [feature, FeatureReadKey::Sketch(4), feature];
    let known = FeatureReadFootprint::new(reads, false);
    assert_eq!(known.keys().len(), 2);
    assert_eq!(known.feature_drivers(), [DatumFeatureId(4)]);
    let changed = |key| BTreeSet::from([key]);
    assert!(known.affected_by(&changed(FeatureReadKey::Sketch(4))));
    assert!(!known.affected_by(&changed(FeatureReadKey::Parameter(4))));
    let unknown = FeatureReadFootprint::new([], true);
    assert!(unknown.has_unattributed_reads());
    assert!(unknown.affected_by(&changed(FeatureReadKey::Parameter(1))));
    assert!(!unknown.affected_by(&BTreeSet::new()), "nothing changed");
}

#[test]
fn a_face_reference_keeps_its_name_and_its_feature() {
    let face = WorkPlaneFaceReference::new(key(1)).unwrap();
    assert_eq!(face.source(), DatumFeatureId(12));
    assert_eq!(face.key(), key(1));
    let text = serde_json::to_string(&face).unwrap();
    let restored: WorkPlaneFaceReference = serde_json::from_str(&text).unwrap();
    assert_eq!(restored, face);
}

#[test]
fn an_edge_or_a_damaged_name_is_not_a_face_reference() {
    let edge = WorkPlaneFaceReference::new(key(2)).unwrap_err();
    assert!(edge.contains("kind 2: expected face kind 1"), "{edge}");
    assert!(WorkPlaneFaceReference::new(vec![1, 2, 3]).is_err());
    assert!(serde_json::from_str::<WorkPlaneFaceReference>("[1,2,3]").is_err());
}

#[test]
fn a_shared_cause_keeps_the_type_and_the_text_of_the_error() {
    let cause = SharedCause::new(RecipeIdError::Exhausted);
    let inner = cause.as_error().downcast_ref::<RecipeIdError>();
    assert_eq!(inner, Some(&RecipeIdError::Exhausted));
    assert_eq!(cause.to_string(), RecipeIdError::Exhausted.to_string());
    assert_eq!(format!("{cause:?}"), "Exhausted");
    assert_eq!(cause, cause.clone());
    assert_ne!(cause, SharedCause::new(RecipeIdError::ZeroId));
}

#[test]
fn identities_show_their_kind_in_debug_text() {
    assert_eq!(format!("{:?}", DatumFeatureId(7)), "FeatureId(7)");
    let entity = SketchLocalEntityId(8);
    assert_eq!(format!("{entity:?}"), "SketchEntityId(8)");
}
