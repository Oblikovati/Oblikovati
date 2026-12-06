// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn rigid_relationship_attaches_to_occurrence_recipe() {
    let mut occurrence = AssemblyOccurrenceRecipe {
        name: "LayoutComponent:1".into(),
        ..Default::default()
    };
    occurrence.relationships.push(AssemblyRelationshipRecipe {
        name: "Rigid:1".into(),
        kind: AssemblyRelationshipKind::Rigid,
        plane: "LayoutComponent:1 <-> LayoutComponent:2".into(),
        offset: 0.0,
        ..Default::default()
    });
    assert_eq!(occurrence.relationships.len(), 1);
    assert_eq!(
        occurrence.relationships[0].kind,
        AssemblyRelationshipKind::Rigid
    );
    assert_eq!(occurrence.relationships[0].name, "Rigid:1");
}

#[test]
fn hidden_and_relationships_round_trip_and_default_omits_them() {
    let plain = AssemblyOccurrenceRecipe {
        name: "Part:1".into(),
        component: "part.opd".into(),
        ..Default::default()
    };
    let plain_json = serde_json::to_string(&plain).unwrap();
    assert!(!plain_json.contains("hidden"));
    assert!(!plain_json.contains("disabled"));
    assert!(!plain_json.contains("relationships"));
    let decoded_plain: AssemblyOccurrenceRecipe = serde_json::from_str(&plain_json).unwrap();
    assert!(!decoded_plain.hidden);
    assert!(!decoded_plain.disabled);
    assert!(decoded_plain.relationships.is_empty());

    let mut custom = plain;
    custom.hidden = true;
    custom.disabled = true;
    custom.relationships.push(AssemblyRelationshipRecipe {
        name: "Rigid:1".into(),
        kind: AssemblyRelationshipKind::Rigid,
        plane: "Part:1 <-> Part:2".into(),
        offset: 0.0,
        ..Default::default()
    });
    let custom_json = serde_json::to_string(&custom).unwrap();
    let decoded: AssemblyOccurrenceRecipe = serde_json::from_str(&custom_json).unwrap();
    assert_eq!(decoded, custom);
}
