// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::part::PartFeatureDefinition;
use crate::feature::work_plane::{WorkPlaneDefinition, WorkPlaneRecipe};
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn key(doc: DocumentGuid, kind: u32, idx: u64) -> Vec<u8> {
    SemanticReferenceName::new(doc, 1, kind, "thicken-offset", "e", &[idx])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn extend_surface_validates_distance_edges_and_recipe_versions() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let body = key(doc, 4, 1);
    let edge1 = key(doc, 2, 1);
    let edge2 = key(doc, 2, 2);
    let base = ExtendSurfaceRecipe {
        version: 1,
        target_body: body.clone(),
        edges: vec![edge1.clone()],
        edge_chain: false,
        extent: ExtendSurfaceExtent::Distance(0.5),
        method: ExtendSurfaceMethod::Extend,
    };
    let def = ExtendSurfaceDefinition::from_recipe(base.clone()).unwrap();
    assert_eq!(def.method(), ExtendSurfaceMethod::Extend);
    assert_eq!(def.extent().distance_cm(), Some(0.5));
    assert!(!def.edge_chain());

    // Reject zero/negative distance and empty/duplicate edges.
    assert!(
        ExtendSurfaceDefinition::from_recipe(ExtendSurfaceRecipe {
            extent: ExtendSurfaceExtent::Distance(0.0),
            ..base.clone()
        })
        .is_err()
    );
    assert!(
        ExtendSurfaceDefinition::from_recipe(ExtendSurfaceRecipe {
            extent: ExtendSurfaceExtent::Distance(-0.5),
            ..base.clone()
        })
        .is_err()
    );
    assert!(
        ExtendSurfaceDefinition::from_recipe(ExtendSurfaceRecipe {
            edges: Vec::new(),
            ..base.clone()
        })
        .is_err()
    );
    assert!(
        ExtendSurfaceDefinition::from_recipe(ExtendSurfaceRecipe {
            edges: vec![edge1.clone(), edge1.clone()],
            ..base.clone()
        })
        .is_err()
    );

    // Stretch + Edge Chain + To extent round-trip through WorkPlaneRecipe v61 / program v71.
    let stretch = ExtendSurfaceDefinition::from_recipe(ExtendSurfaceRecipe {
        edges: vec![edge1, edge2],
        edge_chain: true,
        extent: ExtendSurfaceExtent::Distance(1.0),
        method: ExtendSurfaceMethod::Stretch,
        ..base
    })
    .unwrap();
    let wrapped = PartFeatureDefinition::ExtendSurface(Box::new(stretch));
    assert_eq!(wrapped.kind(), "extend-surface");
    let recipe: WorkPlaneRecipe = wrapped.recipe();
    assert_eq!(recipe.version, 61);
    let restored = WorkPlaneDefinition::from_recipe(recipe).unwrap();
    assert_eq!(restored, wrapped);

    // To extent with OriginPlane validates cleanly.
    let to_origin = ExtendSurfaceDefinition::from_recipe(ExtendSurfaceRecipe {
        version: 1,
        target_body: body,
        edges: vec![key(doc, 2, 3)],
        edge_chain: false,
        extent: ExtendSurfaceExtent::To(ExtendSurfaceTermination::OriginPlane(
            ExtendSurfaceOriginPlane::Yz,
        )),
        method: ExtendSurfaceMethod::Extend,
    })
    .unwrap();
    assert_eq!(to_origin.extent().distance_cm(), None);
}
