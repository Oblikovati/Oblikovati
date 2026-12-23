// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn an_override_wins_over_the_structure_of_a_virtual_component() {
    let mut occ = AssemblyOccurrenceRecipe {
        name: "Component2:1".into(),
        virtual_: true,
        virtual_structure: " Purchased ".into(),
        ..Default::default()
    };
    assert_eq!(effective_bom_structure(&occ), "Purchased");
    occ.bom_structure = "Reference".to_owned();
    assert!(is_bom_structure_overridden(&occ));
    assert_eq!(effective_bom_structure(&occ), "Reference");
    occ.bom_structure = "default".to_owned();
    assert!(!is_bom_structure_overridden(&occ));
    assert_eq!(effective_bom_structure(&occ), "Purchased");
}

#[test]
fn a_component_without_a_structure_is_normal() {
    let occ = AssemblyOccurrenceRecipe::default();
    assert_eq!(effective_bom_structure(&occ), "Normal");
}
