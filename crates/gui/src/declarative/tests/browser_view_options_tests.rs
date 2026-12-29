// SPDX-License-Identifier: GPL-2.0-only
//! A scale that the user types becomes a ratio of whole numbers.

use super::*;

fn parts(raw: &str) -> Option<[u32; 2]> {
    let scale = PartAnnotationScale::from(custom_scale(raw)?);
    Some([scale.numerator, scale.denominator])
}

#[test]
fn a_typed_scale_keeps_its_ratio() {
    assert_eq!(parts("3:2"), Some([3, 2]));
    assert_eq!(parts(" 1 : 4 "), Some([1, 4]));
    assert_eq!(parts("1.5"), Some([3, 2]));
    assert_eq!(parts("0.25"), Some([1, 4]));
    assert_eq!(parts("1.5:3"), Some([1, 2]), "a ratio of decimal numbers");
}

#[test]
fn a_scale_that_is_not_positive_is_none() {
    for raw in ["Auto", "", "0", "0:1", "1:0", "-2:1", "abc", "1e30"] {
        assert_eq!(parts(raw), None, "{raw:?}");
    }
}

#[test]
fn only_a_ratio_without_its_own_row_is_custom() {
    assert!(!is_custom_scale(&GuiAnnotationScale::Auto.into()));
    assert!(!is_custom_scale(&GuiAnnotationScale::Fixed([1, 2]).into()));
    assert!(is_custom_scale(&GuiAnnotationScale::Custom([3, 2]).into()));
}
