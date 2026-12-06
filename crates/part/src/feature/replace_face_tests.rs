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
fn replace_face_recipe_validates_existing_new_uniqueness_and_document() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let other: DocumentGuid = "22222222-3333-4444-5555-666666666666".parse().unwrap();
    let body = sample_ref(doc, 1, 4, "body");
    let existing = sample_ref(doc, 1, 1, "end");
    let offset_body = sample_ref(doc, 2, 4, "srf-body");
    let offset_face = sample_ref(doc, 2, 1, "srf-face");

    let valid = ReplaceFaceRecipe {
        version: 1,
        body: body.clone(),
        existing_faces: vec![existing.clone()],
        new_faces: vec![ReplaceFaceTarget {
            body: offset_body.clone(),
            face: offset_face.clone(),
        }],
        automatic_face_chain: true,
    };
    let def = ReplaceFaceDefinition::from_recipe(valid.clone()).unwrap();
    let resolved = def.resolve().unwrap();
    assert_eq!(resolved.existing_faces.len(), 1);
    assert_eq!(resolved.new_faces.len(), 1);
    assert!(resolved.automatic_face_chain);
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(1)))
    );
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(2)))
    );

    let empty_existing = ReplaceFaceRecipe {
        existing_faces: Vec::new(),
        ..valid.clone()
    };
    assert!(ReplaceFaceDefinition::from_recipe(empty_existing).is_err());

    let empty_new = ReplaceFaceRecipe {
        new_faces: Vec::new(),
        ..valid.clone()
    };
    assert!(ReplaceFaceDefinition::from_recipe(empty_new).is_err());

    let same_face = ReplaceFaceRecipe {
        new_faces: vec![ReplaceFaceTarget {
            body: body.clone(),
            face: existing.clone(),
        }],
        ..valid.clone()
    };
    assert!(ReplaceFaceDefinition::from_recipe(same_face).is_err());

    let wrong_version = ReplaceFaceRecipe {
        version: 2,
        ..valid.clone()
    };
    assert!(ReplaceFaceDefinition::from_recipe(wrong_version).is_err());

    let wrong_doc = ReplaceFaceRecipe {
        new_faces: vec![ReplaceFaceTarget {
            body: sample_ref(other, 2, 4, "srf-body"),
            face: sample_ref(other, 2, 1, "srf-face"),
        }],
        ..valid
    };
    assert!(ReplaceFaceDefinition::from_recipe(wrong_doc).is_err());
}
