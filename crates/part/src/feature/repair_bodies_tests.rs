// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::part::PartFeatureDefinition;
use crate::feature::work_plane::{WorkPlaneDefinition, WorkPlaneRecipe};
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn body_key(doc: DocumentGuid) -> Vec<u8> {
    SemanticReferenceName::new(doc, 3, 4, "derived-part", "body", &[1])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn repair_bodies_validates_operations_and_v77_v67_recipe_round_trip() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let key = body_key(doc);
    let recipe = RepairBodiesRecipe {
        version: 1,
        source_body: key.clone(),
        source_name: "Solid1:1".into(),
        operations: vec![
            RepairBodyOperation::UnstitchFaces {
                face_indices: vec![1],
            },
            RepairBodyOperation::StitchBody {
                tolerance_cm: 0.01,
                result_name: "Base3".into(),
            },
            RepairBodyOperation::ReverseNormalFace { face_index: 1 },
            RepairBodyOperation::HealErrors {
                allowable_change_cm: 0.001,
            },
        ],
        status: RepairBodyStatus::Valid,
    };
    let def = RepairBodiesDefinition::from_recipe(recipe).unwrap();
    assert_eq!(def.body_source(), FeatureId(3));
    assert_eq!(def.source_name(), "Solid1:1");
    assert_eq!(def.effective_body_name(), "Base3");
    assert_eq!(def.status(), RepairBodyStatus::Valid);

    let wrapped = PartFeatureDefinition::RepairBodies(Box::new(def));
    assert_eq!(wrapped.kind(), "repair-bodies");
    let work_recipe: WorkPlaneRecipe = wrapped.recipe();
    assert_eq!(work_recipe.version, 67);
    let restored = WorkPlaneDefinition::from_recipe(work_recipe).unwrap();
    assert_eq!(restored, wrapped);

    assert!(
        RepairBodiesDefinition::from_recipe(RepairBodiesRecipe {
            version: 2,
            source_body: key.clone(),
            source_name: "Solid1:1".into(),
            operations: Vec::new(),
            status: RepairBodyStatus::Unchecked,
        })
        .is_err()
    );
    assert!(
        RepairBodiesDefinition::from_recipe(RepairBodiesRecipe {
            version: 1,
            source_body: key,
            source_name: "Solid1:1".into(),
            operations: vec![RepairBodyOperation::HealErrors {
                allowable_change_cm: 0.0,
            }],
            status: RepairBodyStatus::Unchecked,
        })
        .is_err()
    );
}
