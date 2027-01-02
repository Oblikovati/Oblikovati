// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn replace_many_maps_distinct_sources_to_distinct_output_slots() {
    let mut lineage = BodyLineageIndex::default();
    lineage.register(FeatureId(1)).unwrap();
    lineage.register(FeatureId(2)).unwrap();
    let out0 = BodySlot {
        feature: FeatureId(3),
        output: 0,
    };
    let out1 = BodySlot {
        feature: FeatureId(3),
        output: 1,
    };
    let new_slots = BTreeSet::from([out0, out1]);
    lineage
        .replace_many(
            &[
                (BodySlot::from(FeatureId(1)), out0),
                (BodySlot::from(FeatureId(2)), out1),
            ],
            FeatureId(3),
            new_slots,
        )
        .unwrap();
    assert_eq!(
        lineage.candidates(FeatureId(1)).collect::<Vec<_>>(),
        vec![out0]
    );
    assert_eq!(
        lineage.candidates(FeatureId(2)).collect::<Vec<_>>(),
        vec![out1]
    );
    assert_eq!(
        lineage.candidates(FeatureId(3)).collect::<Vec<_>>(),
        vec![out0, out1]
    );
    assert!(lineage.has_grouped_outputs(FeatureId(3)));
}

#[test]
fn a_body_that_loses_a_face_stays_beside_the_new_body() {
    let mut lineage = BodyLineageIndex::default();
    let (source, edit) = (FeatureId(1), FeatureId(2));
    lineage.register(source).unwrap();
    let before = lineage.clone();
    let (rest, made) = (BodySlot::from(source), BodySlot::from(edit));
    let targets = BTreeSet::from([rest, made]);
    lineage
        .replace_many_with_outputs(&[(rest, targets)], edit, BTreeSet::from([made]))
        .unwrap();
    assert_eq!(lineage.candidates(source).collect::<Vec<_>>(), [rest, made]);
    assert_eq!(lineage.candidates(edit).collect::<Vec<_>>(), [made]);
    assert!(lineage.has_grouped_outputs(source) && !lineage.has_grouped_outputs(edit));
    assert!(lineage.is_reduced_by(edit, rest) && !lineage.is_reduced_by(source, rest));
    let mut carried = before.clone();
    carried.carry_forward_delta(&before, &lineage);
    assert!(carried.is_reduced_by(edit, rest));
}

#[test]
fn a_body_cannot_replace_only_itself() {
    let mut lineage = BodyLineageIndex::default();
    lineage.register(FeatureId(1)).unwrap();
    let (slot, made) = (BodySlot::from(FeatureId(1)), BodySlot::from(FeatureId(2)));
    let only_itself = [(slot, BTreeSet::from([slot]))];
    let refused =
        lineage.replace_many_with_outputs(&only_itself, FeatureId(2), BTreeSet::from([made]));
    assert!(refused.unwrap_err().contains("output slots"));
}
