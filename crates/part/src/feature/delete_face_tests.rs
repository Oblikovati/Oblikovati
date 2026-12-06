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
fn delete_face_recipe_validates_faces_uniqueness_and_document() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let other: DocumentGuid = "22222222-3333-4444-5555-666666666666".parse().unwrap();
    let body = sample_ref(doc, 1, 4, "body");
    let face_a = sample_ref(doc, 1, 1, "end");
    let face_b = sample_ref(doc, 1, 1, "side");

    let valid = DeleteFaceRecipe {
        version: 1,
        body: body.clone(),
        faces: vec![face_a.clone(), face_b.clone()],
        heal_remaining_faces: true,
        select_lump_or_void: false,
    };
    let def = DeleteFaceDefinition::from_recipe(valid.clone()).unwrap();
    let resolved = def.resolve().unwrap();
    assert_eq!(resolved.faces.len(), 2);
    assert!(resolved.heal_remaining_faces);
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(1)))
    );

    let empty = DeleteFaceRecipe {
        faces: Vec::new(),
        ..valid.clone()
    };
    assert!(DeleteFaceDefinition::from_recipe(empty).is_err());

    let duplicate = DeleteFaceRecipe {
        faces: vec![face_a.clone(), face_a],
        ..valid.clone()
    };
    assert!(DeleteFaceDefinition::from_recipe(duplicate).is_err());

    let wrong_version = DeleteFaceRecipe {
        version: 2,
        ..valid.clone()
    };
    assert!(DeleteFaceDefinition::from_recipe(wrong_version).is_err());

    let wrong_doc = DeleteFaceRecipe {
        faces: vec![sample_ref(other, 1, 1, "end")],
        ..valid
    };
    assert!(DeleteFaceDefinition::from_recipe(wrong_doc).is_err());
}
