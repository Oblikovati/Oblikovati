// SPDX-License-Identifier: GPL-2.0-only
//! The saved input of Zero Transforms (#4405).
use super::*;
use oblikovati_foundation::{DocumentGuid, SemanticReferenceName};

fn body(feature: u64) -> Vec<u8> {
    let document: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let name = SemanticReferenceName::new(document, feature, 4, "fixture", "body", &[1]);
    name.unwrap().encode().unwrap()
}

#[test]
fn the_recipe_gives_the_same_definition_and_needs_the_new_program_version() {
    let made = ZeroTransformsDefinition::new(vec![body(3), body(7)]).unwrap();
    let again = ZeroTransformsDefinition::from_recipe(made.recipe()).unwrap();
    assert_eq!(again, made);
    let sources: Vec<_> = made.bodies().map(|(source, _)| source.0).collect();
    assert_eq!(sources, [3, 7]);
    let shared = restore_definition(made.recipe()).unwrap();
    assert_eq!(shared.recipe().version, 91);
    assert!(shared.same_recipe(&restore_definition(made.recipe()).unwrap()));
}

#[test]
fn a_wrong_list_of_bodies_tells_the_cause() {
    for (bodies, cause) in [
        (vec![], "0 bodies"),
        (vec![body(3), body(3)], "2 bodies of which 1"),
        (vec![b"face".to_vec()], "zero transforms body"),
    ] {
        let error = ZeroTransformsDefinition::new(bodies).unwrap_err();
        assert!(error.contains(cause), "{cause}: {error}");
    }
    let newer = ZeroTransformsRecipe {
        version: 2,
        bodies: vec![body(3)],
    };
    let error = ZeroTransformsDefinition::from_recipe(newer).unwrap_err();
    assert!(error.contains("version 2"), "{error}");
}
