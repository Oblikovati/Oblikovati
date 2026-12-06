// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn key(doc: DocumentGuid, kind: u32, idx: u64) -> Vec<u8> {
    SemanticReferenceName::new(doc, 1, kind, "prism", "e", &[idx])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn thicken_offset_validates_distance_rules_per_output_mode() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let body = key(doc, 4, 1);
    let face = key(doc, 1, 2);
    let base = ThickenOffsetRecipe {
        version: 1,
        target_body: body,
        faces: vec![face],
        output: ThickenOutputMode::Solid,
        distance: 0.1,
        direction: ThickenDirection::Positive,
        boolean: ThickenBoolean::NewSolid,
        automatic_face_chain: false,
        automatic_blending: false,
        allow_approximation: false,
        approximation_type: ThickenApproximationType::Mean,
        approximation_tolerance: ThickenApproximationTolerance::Optimized,
        approximation_percent: None,
    };
    let solid = ThickenOffsetDefinition::from_recipe(base.clone()).unwrap();
    assert!(!solid.replaces_target_body());

    // Solid rejects zero and negative distances.
    assert!(
        ThickenOffsetDefinition::from_recipe(ThickenOffsetRecipe {
            distance: 0.0,
            ..base.clone()
        })
        .is_err()
    );
    assert!(
        ThickenOffsetDefinition::from_recipe(ThickenOffsetRecipe {
            distance: -0.1,
            ..base.clone()
        })
        .is_err()
    );

    // Surface accepts zero distance and rejects negative distance.
    let zero_srf = ThickenOffsetDefinition::from_recipe(ThickenOffsetRecipe {
        output: ThickenOutputMode::Surface,
        distance: 0.0,
        ..base.clone()
    })
    .unwrap();
    assert!(!zero_srf.replaces_target_body());
    assert!(
        ThickenOffsetDefinition::from_recipe(ThickenOffsetRecipe {
            output: ThickenOutputMode::Surface,
            distance: -0.1,
            ..base
        })
        .is_err()
    );
}
