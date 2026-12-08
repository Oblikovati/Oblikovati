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
fn finish_recipe_validates_faces_exclusions_and_round_trip() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let other: DocumentGuid = "22222222-3333-4444-5555-666666666666".parse().unwrap();
    let body = sample_ref(doc, 1, 4, "body");
    let face_a = sample_ref(doc, 1, 1, "end");
    let face_b = sample_ref(doc, 1, 1, "side");

    let valid = FinishRecipe {
        version: 1,
        body: body.clone(),
        included_faces: vec![face_a.clone(), face_b.clone()],
        excluded_faces: vec![face_b.clone()],
        finish_type: FinishType::Paint,
        process: "Prime/Paint RAL 3018".into(),
        appearance: "Red".into(),
        thickness: "50 micron".into(),
        hardness: String::new(),
        depth: String::new(),
        description: "Painted top face".into(),
        short_description: "Paint".into(),
        comment: String::new(),
        export_all_parameters: true,
    };
    let def = FinishDefinition::from_recipe(valid.clone()).unwrap();
    let resolved = def.resolve().unwrap();
    assert_eq!(resolved.effective_faces(), vec![face_a.as_slice()]);
    assert!(resolved.export_all_parameters);
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(1)))
    );

    let all_excluded = FinishRecipe {
        included_faces: vec![face_a.clone()],
        excluded_faces: vec![face_a.clone()],
        ..valid.clone()
    };
    assert!(FinishDefinition::from_recipe(all_excluded).is_err());

    let empty = FinishRecipe {
        included_faces: Vec::new(),
        excluded_faces: Vec::new(),
        ..valid.clone()
    };
    assert!(FinishDefinition::from_recipe(empty).is_err());

    let wrong_version = FinishRecipe {
        version: 2,
        ..valid.clone()
    };
    assert!(FinishDefinition::from_recipe(wrong_version).is_err());

    let wrong_doc = FinishRecipe {
        included_faces: vec![sample_ref(other, 1, 1, "end")],
        excluded_faces: Vec::new(),
        ..valid
    };
    assert!(FinishDefinition::from_recipe(wrong_doc).is_err());
}
