// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn body_key(doc: DocumentGuid, feature: u64) -> Vec<u8> {
    SemanticReferenceName::new(doc, feature, 4, "prism", "body", &[feature])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn combine_definition_validates_distinct_bodies_and_records_reads() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let base = body_key(doc, 1);
    let tool_a = body_key(doc, 2);
    let tool_b = body_key(doc, 3);
    let recipe = CombineRecipe {
        version: 1,
        base_body: base.clone(),
        tool_bodies: vec![tool_a.clone(), tool_b.clone()],
        operation: CombineOperation::Cut,
        keep_toolbodies: false,
    };
    let def = CombineDefinition::from_recipe(recipe).unwrap();
    assert_eq!(def.base_source(), FeatureId(1));
    assert_eq!(def.tool_sources(), &[FeatureId(2), FeatureId(3)]);
    assert_eq!(def.operation(), CombineOperation::Cut);
    assert!(!def.keep_toolbodies());
    let reads = def.reads();
    assert!(
        reads
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(1)))
    );
    assert!(
        reads
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(2)))
    );
    assert!(
        reads
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(3)))
    );

    // Reject empty tools
    let empty = CombineRecipe {
        version: 1,
        base_body: base.clone(),
        tool_bodies: vec![],
        operation: CombineOperation::Join,
        keep_toolbodies: true,
    };
    assert!(CombineDefinition::from_recipe(empty).is_err());

    // Reject base reused as tool
    let self_tool = CombineRecipe {
        version: 1,
        base_body: base.clone(),
        tool_bodies: vec![base.clone()],
        operation: CombineOperation::Join,
        keep_toolbodies: false,
    };
    assert!(CombineDefinition::from_recipe(self_tool).is_err());

    // Reject duplicate tools
    let dup_tool = CombineRecipe {
        version: 1,
        base_body: base,
        tool_bodies: vec![tool_a.clone(), tool_a],
        operation: CombineOperation::Intersect,
        keep_toolbodies: false,
    };
    assert!(CombineDefinition::from_recipe(dup_tool).is_err());
}
