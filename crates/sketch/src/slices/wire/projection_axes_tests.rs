// SPDX-License-Identifier: GPL-2.0-only
//! An origin axis is named by its browser row or by its label.
use super::origin_axis;
use oblikovati_foundation::WorkAxisReference;

#[test]
fn only_an_axis_reference_is_an_axis() {
    assert_eq!(
        origin_axis("origin/axis/x"),
        Some(WorkAxisReference::OriginX)
    );
    assert_eq!(origin_axis("Y Axis"), Some(WorkAxisReference::OriginY));
    assert_eq!(
        origin_axis("origin/axis/z"),
        Some(WorkAxisReference::OriginZ)
    );
    assert_eq!(origin_axis("origin/center"), None);
    assert_eq!(origin_axis("origin/axis/w"), None);
}
