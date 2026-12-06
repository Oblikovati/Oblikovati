// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::part::PartFeatureDefinition;
use crate::feature::work_plane::{WorkPlaneDefinition, WorkPlaneRecipe};
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn key(doc: DocumentGuid, kind: u32, idx: u64) -> Vec<u8> {
    SemanticReferenceName::new(doc, 1, kind, "derived-part", "face", &[idx])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn fit_mesh_face_validates_and_roundtrips_v68_v78() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let body = key(doc, 4, 1);
    let f1 = key(doc, 1, 1);
    let f2 = key(doc, 1, 2);
    let base = FitMeshFaceRecipe {
        version: 1,
        target_body: body.clone(),
        facets: vec![f1.clone()],
        face_type: FitMeshFaceType::Plane,
        brush_size: 6,
        tolerance_cm: 0.001,
    };
    let def = FitMeshFaceDefinition::from_recipe(base.clone()).unwrap();
    assert_eq!(def.face_type(), FitMeshFaceType::Plane);
    assert_eq!(def.brush_size(), 6);
    assert!((def.tolerance_cm() - 0.001).abs() < 1e-12);
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(1)))
    );

    // Reject zero brush size, zero/negative tolerance, empty facets, duplicates, and bad version.
    for bad in [
        FitMeshFaceRecipe {
            version: 2,
            ..base.clone()
        },
        FitMeshFaceRecipe {
            brush_size: 0,
            ..base.clone()
        },
        FitMeshFaceRecipe {
            tolerance_cm: 0.0,
            ..base.clone()
        },
        FitMeshFaceRecipe {
            tolerance_cm: -0.01,
            ..base.clone()
        },
        FitMeshFaceRecipe {
            facets: Vec::new(),
            ..base.clone()
        },
        FitMeshFaceRecipe {
            facets: vec![f1.clone(), f1],
            ..base.clone()
        },
    ] {
        assert!(FitMeshFaceDefinition::from_recipe(bad).is_err());
    }

    // Round-trip through WorkPlaneRecipe v68 / program v78.
    let freeform = FitMeshFaceDefinition::from_recipe(FitMeshFaceRecipe {
        facets: vec![f2],
        face_type: FitMeshFaceType::Freeform,
        brush_size: 25,
        tolerance_cm: 0.00484,
        ..base
    })
    .unwrap();
    let wrapped = PartFeatureDefinition::FitMeshFace(Box::new(freeform));
    assert_eq!(wrapped.kind(), "fit-mesh-face");
    let recipe: WorkPlaneRecipe = wrapped.recipe();
    assert_eq!(recipe.version, 68);
    let restored = WorkPlaneDefinition::from_recipe(recipe).unwrap();
    assert_eq!(restored, wrapped);
}
