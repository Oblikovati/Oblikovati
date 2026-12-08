// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn bom_structure_lists_all_five_canonical_options() {
    let labels: Vec<&str> = BomStructure::ALL.iter().map(|b| b.label()).collect();
    assert_eq!(
        labels,
        vec!["Normal", "Inseparable", "Purchased", "Phantom", "Reference"]
    );
    assert_eq!(
        BomStructure::from_label("purchased"),
        Some(BomStructure::Purchased)
    );
}

#[test]
fn empty_name_is_rejected_and_generated_names_skip_existing() {
    assert_eq!(
        validate_component_name("   "),
        Err(EMPTY_COMPONENT_NAME_MESSAGE)
    );
    assert_eq!(
        next_generated_name("Part", &["Part1:1", "Part2:1"]),
        "Part3"
    );
    assert_eq!(
        next_generated_name("Component", &["Component1:1"]),
        "Component2"
    );
    assert_eq!(next_generated_name("Assembly", &[]), "Assembly1");
}

#[test]
fn virtual_occurrence_tracks_default_and_reference_override() {
    let mut occ = build_virtual_occurrence("Component2", BomStructure::Purchased, &[], 1).unwrap();
    assert_eq!(occ.name, "Component2:1");
    assert!(occ.virtual_);
    assert_eq!(occ.virtual_part_number, "Component2");
    assert_eq!(effective_bom_structure(&occ), "Purchased");
    assert_eq!(occurrence_bom_display(&occ), "Default (Purchased)");
    assert!(!is_bom_structure_overridden(&occ));

    occ.bom_structure = "Reference".to_owned();
    assert!(is_bom_structure_overridden(&occ));
    assert_eq!(effective_bom_structure(&occ), "Reference");
    assert_eq!(occurrence_bom_display(&occ), "Reference");

    occ.bom_structure.clear();
    assert!(!is_bom_structure_overridden(&occ));
    assert_eq!(effective_bom_structure(&occ), "Purchased");
    assert_eq!(occurrence_bom_display(&occ), "Default (Purchased)");
}

#[test]
fn file_backed_occurrence_attaches_flush_only_when_constrained() {
    let constrained = build_file_backed_occurrence(
        "Bracket",
        "/tmp/Bracket.opd",
        BomStructure::Normal,
        Some("XY Plane"),
        &[],
        1,
    )
    .unwrap();
    assert_eq!(constrained.name, "Bracket:1");
    assert_eq!(constrained.relationships.len(), 1);
    assert_eq!(constrained.relationships[0].name, "Flush:1");
    assert_eq!(
        constrained.relationships[0].kind,
        AssemblyRelationshipKind::Flush
    );

    let unconstrained = build_file_backed_occurrence(
        "Bracket",
        "/tmp/Bracket.opd",
        BomStructure::Normal,
        None,
        &["Bracket:1"],
        2,
    )
    .unwrap();
    assert_eq!(unconstrained.name, "Bracket:2");
    assert!(unconstrained.relationships.is_empty());
}
