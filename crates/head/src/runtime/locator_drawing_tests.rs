// SPDX-License-Identifier: GPL-2.0-only
use super::{LABEL_LINE, below};

/// The mean label of a deviation from a plane was behind the largest one: "Max: 0.5 mm mm" (#4405).
#[test]
fn a_label_near_other_labels_goes_below_them() {
    let first = ([100, 50], "Mean: 0.333 mm");
    let near = below([112, 47], "Max: 0.5 mm", &[first]);
    assert_eq!(near, [112, 50 + LABEL_LINE]);
    let third = below([112, 47], "Min: 0 mm", &[first, (near, "Max: 0.5 mm")]);
    assert_eq!(third, [112, 50 + 2 * LABEL_LINE]);
}

#[test]
fn a_label_with_enough_space_stays() {
    let first = ([100, 50], "Min: 2 mm");
    for at in [[320, 50], [100, 50 + LABEL_LINE], [100, 50 - LABEL_LINE]] {
        assert_eq!(below(at, "Max: 3 mm", &[first]), at);
    }
}
