// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn origin_items_are_independent_and_changes_are_idempotent() {
    let mut state = OriginVisibility::default();
    for item in OriginItem::ALL {
        assert!(!state.is_visible(item));
        assert!(state.set(item, true));
        assert!(!state.set(item, true));
    }
    assert!(state.set(OriginItem::XAxis, false));
    assert!(!state.is_visible(OriginItem::XAxis));
    assert!(state.is_visible(OriginItem::YAxis));
    assert!(!state.set(OriginItem::XAxis, false));
}

#[test]
fn every_origin_item_has_a_distinct_label() {
    let labels: std::collections::BTreeSet<_> =
        OriginItem::ALL.into_iter().map(OriginItem::label).collect();
    assert_eq!(labels.len(), OriginItem::ALL.len());
    assert_eq!(OriginItem::XAxis.label(), "X Axis");
}
