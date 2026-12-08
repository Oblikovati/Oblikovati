// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn sample_keys() -> (Vec<u8>, Vec<u8>) {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let body = SemanticReferenceName::new(doc, 1, 4, "prism", "body", &[1])
        .unwrap()
        .encode()
        .unwrap();
    let face = SemanticReferenceName::new(doc, 1, 1, "prism", "top", &[1])
        .unwrap()
        .encode()
        .unwrap();
    (body, face)
}

#[test]
fn validates_project_and_wrap_recipes() {
    let (body, face) = sample_keys();
    let project = MarkRecipe {
        version: 1,
        body: body.clone(),
        geometry_sets: vec![MarkGeometrySet {
            sketch: DocumentSketchId(2),
            curves: vec![SketchEntityId(37)],
            mark_type: MarkType::MarkThrough,
        }],
        method: MarkMethod::ProjectToClosestFace,
        faces: Vec::new(),
        automatic_face_chain: false,
        direction: MarkDirection::Positive,
    };
    let def = MarkDefinition::from_recipe(project).unwrap();
    assert_eq!(def.method(), MarkMethod::ProjectToClosestFace);
    assert_eq!(def.geometry_sets().len(), 1);
    assert_eq!(def.geometry_sets()[0].mark_type, MarkType::MarkThrough);

    let wrap_missing_faces = MarkRecipe {
        version: 1,
        body: body.clone(),
        geometry_sets: vec![MarkGeometrySet {
            sketch: DocumentSketchId(2),
            curves: vec![SketchEntityId(37)],
            mark_type: MarkType::MarkSurface,
        }],
        method: MarkMethod::WrapToFace,
        faces: Vec::new(),
        automatic_face_chain: true,
        direction: MarkDirection::Positive,
    };
    assert!(MarkDefinition::from_recipe(wrap_missing_faces).is_err());

    let wrap_ok = MarkRecipe {
        version: 1,
        body,
        geometry_sets: vec![MarkGeometrySet {
            sketch: DocumentSketchId(2),
            curves: vec![SketchEntityId(37)],
            mark_type: MarkType::MarkSurface,
        }],
        method: MarkMethod::WrapToFace,
        faces: vec![face],
        automatic_face_chain: true,
        direction: MarkDirection::Symmetric,
    };
    let wrap_def = MarkDefinition::from_recipe(wrap_ok).unwrap();
    assert!(wrap_def.automatic_face_chain());
    assert_eq!(wrap_def.faces().len(), 1);
}

#[test]
fn rejects_empty_geometry_sets() {
    let (body, _) = sample_keys();
    let recipe = MarkRecipe {
        version: 1,
        body,
        geometry_sets: Vec::new(),
        method: MarkMethod::ProjectToClosestFace,
        faces: Vec::new(),
        automatic_face_chain: false,
        direction: MarkDirection::Positive,
    };
    assert!(MarkDefinition::from_recipe(recipe).is_err());
}
