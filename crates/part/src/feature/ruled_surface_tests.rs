// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn key(doc: DocumentGuid, kind: u32, idx: u64) -> Vec<u8> {
    SemanticReferenceName::new(doc, 1, kind, "ruled-test", "e", &[idx])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn ruled_surface_validates_modes_distance_angle_and_vector() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let body = key(doc, 4, 1);
    let edge1 = key(doc, 2, 1);
    let base = RuledSurfaceRecipe {
        version: 1,
        target_body: body,
        edges: vec![edge1],
        ruled_type: RuledSurfaceType::Normal,
        distance: 1.0,
        angle_deg: 0.0,
        flip: false,
        automatic_edge_chain: true,
        vector: None,
    };
    assert!(RuledSurfaceDefinition::from_recipe(base.clone()).is_ok());
    assert!(
        RuledSurfaceDefinition::from_recipe(RuledSurfaceRecipe {
            distance: 0.0,
            ..base.clone()
        })
        .is_err()
    );
    assert!(
        RuledSurfaceDefinition::from_recipe(RuledSurfaceRecipe {
            distance: -0.1,
            ..base.clone()
        })
        .is_err()
    );
    assert!(
        RuledSurfaceDefinition::from_recipe(RuledSurfaceRecipe {
            ruled_type: RuledSurfaceType::Sweep,
            vector: None,
            ..base.clone()
        })
        .is_err()
    );
    let sweep = RuledSurfaceDefinition::from_recipe(RuledSurfaceRecipe {
        ruled_type: RuledSurfaceType::Sweep,
        vector: Some(RuledSurfaceVector::OriginZ),
        distance: 2.0,
        angle_deg: 180.0,
        ..base
    })
    .unwrap();
    assert_eq!(sweep.distance(), 2.0);
    assert_eq!(sweep.angle_deg(), 180.0);
    assert_eq!(
        sweep
            .vector()
            .and_then(RuledSurfaceVector::origin_direction),
        Some([0.0, 0.0, 1.0])
    );
}
