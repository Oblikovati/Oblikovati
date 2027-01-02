// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::surfacing_feature::OutputRole;
use std::collections::BTreeSet;

/// The key of a body has the tag, and the part has the number. Two bodies cannot have the same one.
#[test]
fn each_surface_has_a_name_and_a_number_of_its_own() {
    let roles = RollPiece::OTHERS.map(OutputRole::Rolled);
    let tags: BTreeSet<_> = roles.iter().map(|role| role.tag()).collect();
    let numbers: BTreeSet<_> = roles.iter().map(|role| role.output()).collect();
    assert_eq!((tags.len(), numbers.len()), (7, 7));
    assert!(!numbers.contains(&RollPiece::FirstRoll.output()));
}

#[test]
fn only_a_trimmed_panel_takes_the_place_of_a_source() {
    let places = RollPiece::OTHERS.map(RollPiece::source);
    assert_eq!(places, [None, None, None, None, None, Some(0), Some(1)]);
    assert!(OutputRole::Rolled(RollPiece::Wall).is_new_body());
    assert!(!OutputRole::Rolled(RollPiece::FirstPanel).is_new_body());
}
