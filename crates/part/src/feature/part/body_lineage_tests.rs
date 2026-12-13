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
