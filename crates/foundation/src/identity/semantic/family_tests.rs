// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn name(role: &str, sources: &[u64]) -> Vec<u8> {
    let document = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let name = SemanticReferenceName::new(document, 1, 2, "mesh", role, sources);
    name.unwrap().encode().unwrap()
}

#[test]
fn a_family_has_only_names_with_another_last_source() {
    let first = name("edge", &[3, 1]);
    let mut families = SemanticFamilies::default();
    families.admit(&first).unwrap();
    let kind = |bytes: &[u8]| families.find(bytes).map(|family| family.kind);
    assert_eq!(kind(&name("edge", &[3, 900])), Some(2));
    let mut zero = first.clone();
    let start = zero.len() - 8;
    zero[start..].fill(0);
    let others = [
        name("edge", &[4, 1]),
        name("edge", &[1]),
        name("rim", &[3, 1]),
        zero,
    ];
    assert_eq!(others.map(|other| kind(&other)), [None; 4]);
}

/// The end of such a name is a part of its role, which has its own check.
#[test]
fn a_name_without_sources_has_no_family_and_a_damaged_name_is_refused() {
    let mut families = SemanticFamilies::default();
    let plain = name("a-long-role", &[]);
    families.admit(&plain).unwrap();
    assert!(families.find(&plain).is_none());
    let short = &plain[..plain.len() - 1];
    assert!(families.admit(short).is_err());
}

#[test]
fn the_oldest_family_goes_when_there_are_too_many() {
    let names: Vec<_> = (1..=5).map(|own| name("edge", &[own, 1])).collect();
    let mut families = SemanticFamilies::default();
    names.iter().for_each(|name| families.admit(name).unwrap());
    let is_kept = names.iter().map(|name| families.find(name).is_some());
    assert_eq!(is_kept.collect::<Vec<_>>(), [false, true, true, true, true]);
}
