// SPDX-License-Identifier: GPL-2.0-only
//! Which body gets a placement after an operation (#4405).
use super::*;
use crate::feature::FeatureId;

fn slot(feature: u64) -> BodySlot {
    FeatureId(feature).into()
}

/// Bodies 1 and 2; only body 2 moved.
fn moved_second() -> BodyLineageIndex {
    let mut lineage = BodyLineageIndex::default();
    lineage.register(FeatureId(1)).unwrap();
    lineage.register(FeatureId(2)).unwrap();
    lineage.add_motions(slot(2), &[ResolvedBodyMotion::Translation([3.0, 0.0, 0.0])]);
    lineage
}

fn x_of(lineage: &BodyLineageIndex, slot: BodySlot) -> f64 {
    lineage.placement(slot).translation()[0]
}

#[test]
fn a_placement_goes_to_the_replacement_and_ends_with_the_body() {
    let mut lineage = moved_second();
    lineage.replace(slot(2), FeatureId(3)).unwrap();
    assert_eq!(
        (x_of(&lineage, slot(2)), x_of(&lineage, slot(3))),
        (0.0, 3.0)
    );
    lineage.retire(slot(3));
    assert_eq!(x_of(&lineage, slot(3)), 0.0);
}

#[test]
fn a_joined_body_keeps_the_placement_of_the_first_source() {
    for (sources, expected) in [([1, 2], 0.0), ([2, 1], 3.0)] {
        let mut lineage = moved_second();
        let pairs = sources.map(|source| (slot(source), slot(3)));
        let made = BTreeSet::from([slot(3)]);
        lineage.replace_many(&pairs, FeatureId(3), made).unwrap();
        assert_eq!(x_of(&lineage, slot(3)), expected);
    }
}

#[test]
fn each_piece_of_a_body_gets_its_placement() {
    let mut lineage = moved_second();
    let targets = BTreeSet::from([slot(2), slot(3)]);
    let made = BTreeSet::from([slot(3)]);
    lineage
        .replace_many_with_outputs(&[(slot(2), targets)], FeatureId(3), made)
        .unwrap();
    assert_eq!(
        (x_of(&lineage, slot(2)), x_of(&lineage, slot(3))),
        (3.0, 3.0)
    );
}

#[test]
fn a_kept_result_changes_only_the_placements_of_its_feature() {
    let before = moved_second();
    let mut after = before.clone();
    after.zero_placement(slot(2));
    after.add_motions(slot(1), &[ResolvedBodyMotion::Translation([5.0, 0.0, 0.0])]);
    let mut target = before.clone();
    target.register(FeatureId(9)).unwrap();
    target.add_motions(slot(9), &[ResolvedBodyMotion::Translation([7.0, 0.0, 0.0])]);
    target.carry_forward_delta(&before, &after);
    assert_eq!([1, 2, 9].map(|it| x_of(&target, slot(it))), [5.0, 0.0, 7.0]);
}
