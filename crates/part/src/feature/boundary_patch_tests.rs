// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn curve(sketch: u64, entity: u64) -> BoundaryCurveRef {
    BoundaryCurveRef::SketchCurve {
        sketch: DocumentSketchId(sketch),
        entity: SketchEntityId(entity),
    }
}

#[test]
fn validates_recipe_and_tracks_sketch_reads() {
    let recipe = BoundaryPatchRecipe {
        version: 1,
        automatic_edge_chain: true,
        edge_sets: vec![BoundaryEdgeSet {
            edges: vec![curve(1, 6), curve(1, 7), curve(1, 8), curve(1, 9)],
            condition: BoundaryCondition::Tangent,
            weight: 0.7,
        }],
        guide_rails: vec![],
        require_planar: false,
    };
    let def = BoundaryPatchDefinition::from_recipe(recipe.clone()).unwrap();
    assert_eq!(def.recipe(), recipe);
    assert_eq!(def.edge_sets()[0].condition, BoundaryCondition::Tangent);
    assert!((def.edge_sets()[0].weight - 0.7).abs() < 1e-12);
    assert!(def.reads().keys().contains(&FeatureReadKey::Sketch(1)));
}

#[test]
fn rejects_invalid_version_empty_sets_negative_weight_and_duplicates() {
    let base = BoundaryPatchRecipe {
        version: 1,
        automatic_edge_chain: false,
        edge_sets: vec![BoundaryEdgeSet {
            edges: vec![curve(1, 6)],
            condition: BoundaryCondition::Free,
            weight: 1.0,
        }],
        guide_rails: vec![],
        require_planar: false,
    };
    assert!(
        BoundaryPatchDefinition::from_recipe(BoundaryPatchRecipe {
            version: 2,
            ..base.clone()
        })
        .is_err()
    );
    assert!(
        BoundaryPatchDefinition::from_recipe(BoundaryPatchRecipe {
            edge_sets: vec![],
            ..base.clone()
        })
        .is_err()
    );
    assert!(
        BoundaryPatchDefinition::from_recipe(BoundaryPatchRecipe {
            edge_sets: vec![BoundaryEdgeSet {
                edges: vec![curve(1, 6)],
                condition: BoundaryCondition::Tangent,
                weight: -0.1,
            }],
            ..base.clone()
        })
        .is_err()
    );
    assert!(
        BoundaryPatchDefinition::from_recipe(BoundaryPatchRecipe {
            guide_rails: vec![curve(1, 6)],
            ..base
        })
        .is_err()
    );
}
