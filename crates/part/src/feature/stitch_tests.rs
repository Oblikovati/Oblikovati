// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::work_plane::{PartFeatureProgramRecipe, WorkPlaneDefinition};
use crate::feature::{AuthoredFeature, FeatureSequence};
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn body_key(doc: DocumentGuid, feature: u64) -> Vec<u8> {
    SemanticReferenceName::new(doc, feature, 4, "thicken-offset", "body", &[1])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn stitch_validates_inputs_and_round_trips_v74_v64() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let s1 = body_key(doc, 2);
    let s2 = body_key(doc, 3);
    let recipe = StitchRecipe {
        version: 1,
        surfaces: vec![s1.clone(), s2.clone()],
        maintain_as_surface: true,
        maximum_tolerance_mm: 0.5,
        show_edge_conditions: true,
        show_near_tangent: true,
    };
    let def = StitchDefinition::from_recipe(recipe.clone()).unwrap();
    assert_eq!(def.surfaces().len(), 2);
    assert_eq!(def.surface_sources(), &[FeatureId(2), FeatureId(3)]);
    assert!((def.resolve().maximum_tolerance_cm - 0.05).abs() < 1e-12);

    // Rejects fewer than 2 surfaces, duplicates, and non-positive tolerance.
    assert!(
        StitchDefinition::from_recipe(StitchRecipe {
            surfaces: vec![s1.clone()],
            ..recipe.clone()
        })
        .is_err()
    );
    assert!(
        StitchDefinition::from_recipe(StitchRecipe {
            surfaces: vec![s1.clone(), s1],
            ..recipe.clone()
        })
        .is_err()
    );
    assert!(
        StitchDefinition::from_recipe(StitchRecipe {
            maximum_tolerance_mm: 0.0,
            ..recipe.clone()
        })
        .is_err()
    );

    // Verify exact source version 64 and program version 74 round-trip.
    let wp_def = WorkPlaneDefinition::Stitch(Box::new(def.clone()));
    let wp_recipe = wp_def.recipe();
    assert_eq!(wp_recipe.version, 64);
    let restored = WorkPlaneDefinition::from_recipe(wp_recipe).unwrap();
    assert_eq!(restored, wp_def);

    let mut seq = FeatureSequence::default();
    let origin_plane = crate::sketch::SketchPlane::xy();
    seq.append(AuthoredFeature::new(
        FeatureId(2),
        "OffsetSrf1",
        WorkPlaneDefinition::Fixed(origin_plane),
        FeatureReadFootprint::default(),
    ))
    .unwrap();
    seq.append(AuthoredFeature::new(
        FeatureId(3),
        "OffsetSrf2",
        WorkPlaneDefinition::Fixed(origin_plane),
        FeatureReadFootprint::default(),
    ))
    .unwrap();
    seq.append(AuthoredFeature::new(
        FeatureId(4),
        "Stitch Surface1",
        wp_def,
        def.reads(),
    ))
    .unwrap();
    let program: PartFeatureProgramRecipe = seq.part_recipe().unwrap();
    assert_eq!(program.version, 74);
    let restored_seq = FeatureSequence::from_part_recipe(&program).unwrap();
    assert_eq!(restored_seq.features().len(), 3);
}
