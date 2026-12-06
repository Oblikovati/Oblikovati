// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn sample_keys() -> (Vec<u8>, Vec<u8>) {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let body = SemanticReferenceName::new(doc, 1, 4, "revolve", "body", &[1])
        .unwrap()
        .encode()
        .unwrap();
    let face = SemanticReferenceName::new(doc, 1, 1, "revolve", "side", &[1])
        .unwrap()
        .encode()
        .unwrap();
    (body, face)
}

fn sample_spec() -> ThreadSpecification {
    ThreadSpecification {
        thread_type: "ANSI Metric M Profile".into(),
        size: "9".into(),
        designation: "M9x1.25".into(),
        class: "6H".into(),
        handedness: ThreadHandedness::RightHand,
    }
}

#[test]
fn validates_partial_depth_and_offset_resolution() {
    let (body, face) = sample_keys();
    let recipe = ThreadRecipe {
        version: 1,
        body: body.clone(),
        face: face.clone(),
        full_depth: false,
        depth: Some(DatumLength::Constant(2.0)),
        offset: Some(DatumLength::Constant(9.9)),
        display_in_model: true,
        spec: sample_spec(),
    };
    let def = ThreadDefinition::from_recipe(recipe).unwrap();
    let params = ParameterCollection::new(crate::units::UnitsOfMeasure::default());
    let resolved = def.resolve(&params).unwrap();
    assert!(!resolved.full_depth);
    assert_eq!(resolved.depth_cm, Some(2.0));
    assert_eq!(resolved.offset_cm, 9.9);
    assert!(resolved.display_in_model);
}

#[test]
fn rejects_zero_partial_depth() {
    let (body, face) = sample_keys();
    let recipe = ThreadRecipe {
        version: 1,
        body,
        face,
        full_depth: false,
        depth: Some(DatumLength::Constant(0.0)),
        offset: Some(DatumLength::Constant(0.0)),
        display_in_model: true,
        spec: sample_spec(),
    };
    assert!(ThreadDefinition::from_recipe(recipe).is_err());
}
