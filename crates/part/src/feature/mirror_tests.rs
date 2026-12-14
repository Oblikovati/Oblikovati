// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn body_key(doc: DocumentGuid, feature: u64) -> Vec<u8> {
    SemanticReferenceName::new(doc, feature, 4, "prism", "body", &[1])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn v1_mirror_recipe_stays_backward_compatible() {
    let json = r#"{"sources":[2],"origin":[0.0,0.0,0.0],"normal":[1.0,0.0,0.0]}"#;
    let recipe: MirrorRecipe = serde_json::from_str(json).unwrap();
    assert_eq!(recipe.version, 1);
    assert!(!recipe.uses_v2_fields());
    let def = MirrorDefinition::new(recipe).unwrap();
    assert_eq!(def.recipe().version, 1);
    assert!(def.replaces_target_body());
    let encoded = serde_json::to_string(def.recipe()).unwrap();
    assert!(!encoded.contains("\"version\""));
    assert!(!encoded.contains("\"mode\""));
}

#[test]
fn v2_solid_mirror_validates_target_and_surfaces() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let mut recipe = MirrorRecipe::v1_features(Vec::new(), [0.0; 3], [0.0, 1.0, 0.0]);
    recipe.version = 2;
    recipe.mode = MirrorMode::Solid;
    recipe.target_body = Some(body_key(doc, 3));
    recipe.included_surfaces = vec![FeatureId(4)];
    recipe.plane_ref = Some(MirrorPlaneRef::Origin(MirrorOriginPlane::Xz));
    let def = MirrorDefinition::new(recipe).unwrap();
    assert_eq!(def.recipe().version, 2);
    assert!(!def.replaces_target_body());
    assert_eq!(def.solid_body_source(), Some(FeatureId(3)));
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(3)))
    );
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(4)))
    );
}

#[test]
fn v2_multibody_solid_mirror_validates_additional_targets_and_rejects_duplicates() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let k1 = body_key(doc, 1);
    let k2 = body_key(doc, 2);
    let mut recipe = MirrorRecipe::v1_features(Vec::new(), [0.0; 3], [0.0, 0.0, 1.0]);
    recipe.version = 2;
    recipe.mode = MirrorMode::Solid;
    recipe.target_body = Some(k1.clone());
    recipe.additional_target_bodies = vec![k2.clone()];
    recipe.solid_operation = MirrorSolidOperation::Join;
    let def = MirrorDefinition::new(recipe.clone()).unwrap();
    assert_eq!(def.target_bodies(), vec![k1.as_slice(), k2.as_slice()]);
    assert_eq!(def.solid_body_sources(), &[FeatureId(1), FeatureId(2)]);
    assert_eq!(def.solid_body_source(), Some(FeatureId(1)));
    assert!(def.replaces_target_body());
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(1)))
    );
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(2)))
    );

    let mut dup = recipe.clone();
    dup.additional_target_bodies = vec![k1.clone()];
    assert!(MirrorDefinition::new(dup).is_err());

    let mut feat = MirrorRecipe::v1_features(vec![FeatureId(1)], [0.0; 3], [1.0, 0.0, 0.0]);
    feat.additional_target_bodies = vec![k2];
    assert!(MirrorDefinition::new(feat).is_err());
}
