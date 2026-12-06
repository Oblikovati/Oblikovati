// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn key(doc: DocumentGuid, feature: u64, kind: u32, tag: &str) -> Vec<u8> {
    SemanticReferenceName::new(doc, feature, kind, "prism", tag, &[1])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn recipe_validates_points_orientation_and_reads() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let recipe = SketchDrivenPatternRecipe {
        sources: vec![FeatureId(4)],
        point_sketch: DocumentSketchId(2),
        points: vec![SketchEntityId(1), SketchEntityId(2)],
        orientation: SketchDrivenPatternOrientation::ReferenceFace,
        reference_face: Some(key(doc, 1, 1, "face")),
        base_point: Some(SketchDrivenPatternBasePoint::Vertex(key(
            doc, 1, 3, "vertex",
        ))),
        target_body: Some(key(doc, 1, 4, "body")),
        compute_method: SketchDrivenPatternComputeMethod::Adjust,
    };
    let def = SketchDrivenPatternDefinition::new(recipe.clone()).unwrap();
    assert!(def.same_recipe(&SketchDrivenPatternDefinition::new(recipe).unwrap()));
    assert_eq!(def.reference_face_source(), Some(FeatureId(1)));
    assert_eq!(def.base_point_source(), Some(FeatureId(1)));
    assert_eq!(def.target_body_source(), Some(FeatureId(1)));
    let reads = def.reads();
    assert!(
        reads
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(4)))
    );
    assert!(reads.keys().contains(&FeatureReadKey::Sketch(2)));
}

#[test]
fn reference_orientation_requires_reference_face() {
    let recipe = SketchDrivenPatternRecipe {
        sources: vec![FeatureId(4)],
        point_sketch: DocumentSketchId(2),
        points: vec![SketchEntityId(1)],
        orientation: SketchDrivenPatternOrientation::ReferenceFace,
        reference_face: None,
        base_point: None,
        target_body: None,
        compute_method: SketchDrivenPatternComputeMethod::Identical,
    };
    assert!(SketchDrivenPatternDefinition::new(recipe).is_err());
}
