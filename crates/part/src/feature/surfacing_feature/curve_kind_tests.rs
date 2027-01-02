// SPDX-License-Identifier: GPL-2.0-only
//! Each kind of curve has a name of its own.
use super::{NAMES, SurfacingCurveKind};
use std::collections::BTreeSet;

#[test]
fn the_last_kind_is_in_the_table() {
    assert_eq!(NAMES.len(), SurfacingCurveKind::BrokenCurve as usize + 1);
    for (place, (kind, ..)) in NAMES.iter().enumerate() {
        assert_eq!(*kind as usize, place);
    }
}

#[test]
fn no_two_kinds_have_the_same_name() {
    let names = NAMES.iter().map(|(kind, ..)| kind.browser_kind_name());
    assert_eq!(names.collect::<BTreeSet<_>>().len(), NAMES.len());
    assert_eq!(
        SurfacingCurveKind::RailedCurve.default_feature_prefix(),
        "TransformedCurve"
    );
}
