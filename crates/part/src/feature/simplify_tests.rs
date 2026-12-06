// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn body_ref(doc: DocumentGuid, id: u64) -> Vec<u8> {
    SemanticReferenceName::new(doc, id, 4, "prism", "body", &[1])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn simplify_recipe_validates_presets_bodies_and_ranges() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let mut recipe = SimplifyRecipe::for_preset(SimplifyPreset::NoSimplification);
    assert!(!recipe.exclude_by_size);
    assert_eq!(recipe.remove_holes.mode, SimplifyRemovalMode::None);
    assert_eq!(recipe.remove_tunnels, SimplifyRemovalMode::None);

    recipe.selected_bodies = vec![body_ref(doc, 2)];
    recipe.envelope_mode = SimplifyEnvelopeMode::SelectedBodies;
    recipe.envelope_bodies = vec![body_ref(doc, 3)];
    let def = SimplifyDefinition::from_recipe(recipe.clone()).unwrap();
    assert_eq!(def.body_sources(), &[FeatureId(2), FeatureId(3)]);
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(2)))
    );

    let dup = SimplifyRecipe {
        selected_bodies: vec![body_ref(doc, 2), body_ref(doc, 2)],
        ..recipe.clone()
    };
    assert!(SimplifyDefinition::from_recipe(dup).is_err());

    let bad_size = SimplifyRecipe {
        exclude_by_size: true,
        max_diagonal_cm: 0.0,
        ..recipe.clone()
    };
    assert!(SimplifyDefinition::from_recipe(bad_size).is_err());

    let bad_version = SimplifyRecipe {
        version: 2,
        ..recipe
    };
    assert!(SimplifyDefinition::from_recipe(bad_version).is_err());
}
