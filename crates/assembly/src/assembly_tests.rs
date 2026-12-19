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

#[test]
fn constraint_type_names_parse_case_insensitively_with_flush_fallback() {
    let cases = [
        ("Mate", AssemblyRelationshipKind::Mate),
        ("ANGLE", AssemblyRelationshipKind::Angle),
        ("tangent", AssemblyRelationshipKind::Tangent),
        ("Insert", AssemblyRelationshipKind::Insert),
        ("symmetry", AssemblyRelationshipKind::Symmetry),
        ("RotateRotate", AssemblyRelationshipKind::Rotation),
        ("rotation", AssemblyRelationshipKind::Rotation),
        ("motion", AssemblyRelationshipKind::Rotation),
        (
            "RotateTranslate",
            AssemblyRelationshipKind::RotationTranslation,
        ),
        ("transitional", AssemblyRelationshipKind::Transitional),
        ("flush", AssemblyRelationshipKind::Flush),
        ("unknown", AssemblyRelationshipKind::Flush),
    ];
    for (raw, kind) in cases {
        assert_eq!(
            AssemblyRelationshipKind::from_constraint_type_name(raw),
            kind,
            "{raw}"
        );
    }
}

#[test]
fn constraint_solution_names_map_to_kind_specific_indices() {
    use AssemblyRelationshipKind as K;
    let cases = [
        (K::Angle, "Undirected", 1),
        (K::Angle, "explicit", 2),
        (K::Angle, "explicit_reference", 2),
        (K::Angle, "directed", 0),
        (K::Tangent, "outside", 1),
        (K::Tangent, "inside", 0),
        (K::Mate, "aligned", 1),
        (K::Insert, "Aligned", 1),
        (K::Flush, "aligned", 0),
    ];
    for (kind, raw, index) in cases {
        assert_eq!(kind.solution_index(raw), index, "{kind:?} {raw}");
    }
}
