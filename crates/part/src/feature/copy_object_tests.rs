// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::part::PartFeatureDefinition;
use crate::feature::work_plane::{WorkPlaneDefinition, WorkPlaneRecipe};
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn body_key(doc: DocumentGuid, feature_id: u64) -> Vec<u8> {
    SemanticReferenceName::new(doc, feature_id, 4, "extrude", "body", &[1])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn copy_object_validates_and_roundtrips_v74_v84() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let b1 = body_key(doc, 1);
    let b2 = body_key(doc, 2);
    let b3 = body_key(doc, 3);

    let composite = CopyObjectRecipe {
        version: 1,
        source_bodies: vec![b1.clone(), b2.clone()],
        method: CopyObjectMethod::CreateObject,
        output: CopyObjectOutput::Composite,
        existing_target: None,
        delete_original: false,
    };
    let def = CopyObjectDefinition::from_recipe(composite.clone()).unwrap();
    assert_eq!(def.method(), CopyObjectMethod::CreateObject);
    assert_eq!(def.output(), CopyObjectOutput::Composite);
    assert!(!def.delete_original());
    assert!(!def.replaces_target_body());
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

    // Round-trip through WorkPlaneRecipe v74 / program v84.
    let wrapped = PartFeatureDefinition::CopyObject(Box::new(def));
    assert_eq!(wrapped.kind(), "copy-object");
    let recipe: WorkPlaneRecipe = wrapped.recipe();
    assert_eq!(recipe.version, 74);
    let restored = WorkPlaneDefinition::from_recipe(recipe).unwrap();
    assert_eq!(restored, wrapped);

    // JoinExisting requires an existing target distinct from source bodies.
    let join_ok = CopyObjectRecipe {
        version: 1,
        source_bodies: vec![b1.clone()],
        method: CopyObjectMethod::JoinExisting,
        output: CopyObjectOutput::Surface,
        existing_target: Some(b3.clone()),
        delete_original: true,
    };
    let join_def = CopyObjectDefinition::from_recipe(join_ok).unwrap();
    assert!(join_def.replaces_target_body());
    assert!(join_def.delete_original());

    // Reject invalid versions, empty bodies, duplicates, missing/conflicting target.
    for bad in [
        CopyObjectRecipe {
            version: 2,
            ..composite.clone()
        },
        CopyObjectRecipe {
            source_bodies: Vec::new(),
            ..composite.clone()
        },
        CopyObjectRecipe {
            source_bodies: vec![b1.clone(), b1.clone()],
            ..composite.clone()
        },
        CopyObjectRecipe {
            existing_target: Some(b3.clone()),
            ..composite.clone()
        },
        CopyObjectRecipe {
            method: CopyObjectMethod::JoinExisting,
            existing_target: None,
            ..composite.clone()
        },
        CopyObjectRecipe {
            method: CopyObjectMethod::JoinExisting,
            existing_target: Some(b1),
            ..composite
        },
    ] {
        assert!(CopyObjectDefinition::from_recipe(bad).is_err());
    }
}
