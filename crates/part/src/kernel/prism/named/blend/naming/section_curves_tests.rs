// SPDX-License-Identifier: GPL-2.0-only
use super::place_number;

#[test]
fn each_place_has_its_own_positive_number() {
    assert_eq!([0, -1, 1, -2, 2].map(place_number), [1, 2, 3, 4, 5]);
}
