// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::{AuthoredFeature, FeatureSequence, part::PartFeatureDefinition},
    identity::{DocumentGuid, SemanticReferenceName},
};

fn body_key(doc: DocumentGuid, context: u64) -> Vec<u8> {
    SemanticReferenceName::new(doc, context, 4, "sculpt", "body", &[1])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn sculpt_recipe_roundtrip_and_versions() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let surf = body_key(doc, 3);
    let solid = body_key(doc, 2);
    let recipe = SculptRecipe {
        version: 1,
        operation: SculptOperation::Remove,
        surfaces: vec![SculptSurfaceSelection {
            body: surf.clone(),
            side: SculptSurfaceSide::Direction1,
        }],
        target_solid: Some(solid.clone()),
    };
    let def = SculptDefinition::from_recipe(recipe.clone()).unwrap();
    assert_eq!(def.recipe(), recipe);
    assert_eq!(def.operation(), SculptOperation::Remove);
    assert_eq!(def.surface_sources(), &[FeatureId(3)]);
    assert_eq!(def.target_solid_source(), Some(FeatureId(2)));

    let mut seq = FeatureSequence::default();
    for id in [FeatureId(2), FeatureId(3)] {
        seq.append(AuthoredFeature::new(
            id,
            &format!("Stub{}", id.0),
            PartFeatureDefinition::Fixed(crate::sketch::SketchPlane::xy()),
            FeatureReadFootprint::default(),
        ))
        .unwrap();
    }
    seq.append(AuthoredFeature::new(
        FeatureId(4),
        "Sculpt1",
        PartFeatureDefinition::Sculpt(Box::new(def.clone())),
        def.reads(),
    ))
    .unwrap();
    let program = seq.part_recipe().unwrap();
    assert_eq!(program.version, 73);
    assert_eq!(program.features[2].definition.version, 63);
    let restored = FeatureSequence::from_part_recipe(&program).unwrap();
    assert_eq!(
        restored.get(FeatureId(4)).unwrap().definition(),
        &PartFeatureDefinition::Sculpt(Box::new(def))
    );
}

#[test]
fn sculpt_validation_rejects_invalid_configurations() {
    let doc: DocumentGuid = "22222222-2222-3333-4444-555555555555".parse().unwrap();
    let surf = body_key(doc, 3);
    let solid = body_key(doc, 2);
    assert!(
        SculptDefinition::from_recipe(SculptRecipe {
            version: 2,
            operation: SculptOperation::Remove,
            surfaces: vec![SculptSurfaceSelection {
                body: surf.clone(),
                side: SculptSurfaceSide::Direction1,
            }],
            target_solid: Some(solid.clone()),
        })
        .is_err()
    );
    assert!(
        SculptDefinition::from_recipe(SculptRecipe {
            version: 1,
            operation: SculptOperation::Remove,
            surfaces: Vec::new(),
            target_solid: Some(solid.clone()),
        })
        .is_err()
    );
    assert!(
        SculptDefinition::from_recipe(SculptRecipe {
            version: 1,
            operation: SculptOperation::Remove,
            surfaces: vec![SculptSurfaceSelection {
                body: surf.clone(),
                side: SculptSurfaceSide::Direction1,
            }],
            target_solid: None,
        })
        .is_err()
    );
    assert!(
        SculptDefinition::from_recipe(SculptRecipe {
            version: 1,
            operation: SculptOperation::NewSolid,
            surfaces: vec![SculptSurfaceSelection {
                body: surf.clone(),
                side: SculptSurfaceSide::Direction1,
            }],
            target_solid: Some(solid),
        })
        .is_err()
    );
    assert!(
        SculptDefinition::from_recipe(SculptRecipe {
            version: 1,
            operation: SculptOperation::NewSolid,
            surfaces: vec![SculptSurfaceSelection {
                body: surf,
                side: SculptSurfaceSide::Both,
            }],
            target_solid: None,
        })
        .is_ok()
    );
}
