// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn two_curves_must_be_of_one_finished_sketch() {
    let named = |items: &[&str]| {
        let items: Vec<String> = items.iter().map(|item| (*item).to_owned()).collect();
        curves_of_one_sketch(&items)
    };
    let planar = named(&["sketch:2/entity/5", "sketch:2/entity/7"]).expect("one sketch");
    let ids = vec![SketchEntityId(5), SketchEntityId(7)];
    assert_eq!(planar, (Some(DocumentSketchId(2)), ids));
    let spatial = named(&["entity:5"]).expect("a 3D curve");
    assert_eq!(spatial, (None, vec![SketchEntityId(5)]));
    for mixed in [
        ["sketch:2/entity/5", "sketch:3/entity/7"],
        ["sketch:2/entity/5", "entity:7"],
        ["entity:5", "edge:7"],
    ] {
        let cause = named(&mixed).expect_err("refused").to_string();
        assert!(cause.contains(mixed[1]), "{cause}");
    }
}
