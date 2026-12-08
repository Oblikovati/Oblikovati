// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn sample_ref(doc: DocumentGuid, id: u64, kind: u32, tag: &str) -> Vec<u8> {
    SemanticReferenceName::new(doc, id, kind, "prism", tag, &[1])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn draft_recipe_validates_angle_and_parting_tool() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let body = sample_ref(doc, 1, 4, "body");
    let top = sample_ref(doc, 1, 1, "top");
    let side = sample_ref(doc, 1, 1, "side");
    let valid = DraftRecipe {
        version: 1,
        body: body.clone(),
        mode: DraftMode::PartingTool,
        pull_direction: top.clone(),
        parting_tool: Some(DraftPartingTool::OriginPlane(HoleOriginPlane::Xz)),
        faces: vec![side.clone()],
        angle_deg: 2.5,
        angle_mode: DraftAngleMode::Relative,
        direction_flipped: false,
        automatic_blending: true,
        tangent_propagation: true,
    };
    let def = DraftDefinition::from_recipe(valid.clone()).unwrap();
    assert_eq!(def.resolve().unwrap().angle_deg, 2.5);
    assert!(def.resolve().unwrap().tangent_propagation);
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(1)))
    );

    let fixed_work_plane = DraftRecipe {
        mode: DraftMode::FixedPlane,
        pull_direction: Vec::new(),
        parting_tool: Some(DraftPartingTool::WorkPlane(FeatureId(5))),
        ..valid.clone()
    };
    let wp_def = DraftDefinition::from_recipe(fixed_work_plane).unwrap();
    assert!(
        wp_def
            .reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(5)))
    );

    let zero = DraftRecipe {
        angle_deg: 0.0,
        ..valid.clone()
    };
    let err = DraftDefinition::from_recipe(zero).unwrap_err();
    assert!(err.contains("(0, 90)"), "{err}");

    let missing_parting = DraftRecipe {
        parting_tool: None,
        ..valid
    };
    assert!(DraftDefinition::from_recipe(missing_parting).is_err());
}
