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
fn imate_recipe_validates_entity_version_and_matching_list() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let other: DocumentGuid = "22222222-3333-4444-5555-666666666666".parse().unwrap();
    let body = sample_ref(doc, 1, 4, "body");
    let face = sample_ref(doc, 1, 1, "side");

    let valid = IMateRecipe {
        version: 1,
        body: body.clone(),
        entity: face.clone(),
        category: IMateCategory::Assembly,
        assembly_type: IMateAssemblyType::Mate,
        motion_type: IMateMotionType::Rotation,
        solution: IMateSolution::Mate,
        offset: "2 mm".into(),
        angle: "0.00 deg".into(),
        ratio: "1.000".into(),
        max_limit_enabled: true,
        max_limit: "2.000 mm".into(),
        min_limit_enabled: true,
        min_limit: "2.000 mm".into(),
        matching_list: vec!["CaptureMate".into()],
        suppressed: false,
    };
    let def = IMateDefinition::from_recipe(valid.clone()).unwrap();
    let resolved = def.resolve().unwrap();
    assert_eq!(resolved.offset, "2 mm");
    assert_eq!(resolved.matching_list, vec!["CaptureMate"]);
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(1)))
    );

    let wrong_version = IMateRecipe {
        version: 2,
        ..valid.clone()
    };
    assert!(IMateDefinition::from_recipe(wrong_version).is_err());

    let empty_entity = IMateRecipe {
        entity: Vec::new(),
        ..valid.clone()
    };
    assert!(IMateDefinition::from_recipe(empty_entity).is_err());

    let wrong_doc = IMateRecipe {
        entity: sample_ref(other, 1, 1, "side"),
        ..valid.clone()
    };
    assert!(IMateDefinition::from_recipe(wrong_doc).is_err());

    let empty_match = IMateRecipe {
        matching_list: vec!["  ".into()],
        ..valid
    };
    assert!(IMateDefinition::from_recipe(empty_match).is_err());
}
