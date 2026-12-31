// SPDX-License-Identifier: GPL-2.0-only
//! Which bodies one hit of Pick by Layer takes (#4405).
use super::*;

fn body(index: i64, key: &str) -> BodyInfo {
    BodyInfo {
        index,
        key: key.into(),
        ..Default::default()
    }
}

#[test]
fn a_hit_takes_its_layer_and_a_body_without_a_layer_takes_the_default_one() {
    let layer = BodyCollectionInfo {
        body_keys: Some(vec!["0A".into(), "0b".into()]),
        ..Default::default()
    };
    let bodies = [body(0, "0a"), body(1, "0b"), body(2, "0c"), body(3, "0d")];
    let taken = |hit: &str| on_same_layers(std::slice::from_ref(&layer), &bodies, &[hit.into()]);
    assert_eq!(taken("body/1"), ["body/0", "body/1"]);
    assert_eq!(taken("body/2"), ["body/2", "body/3"]);
    assert!(taken("body/9").is_empty());
}
