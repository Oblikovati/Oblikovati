// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn the_nearest_part_stays_on_the_line() {
    let line = [[0, 0], [10, 0]];
    assert_eq!(nearest_part([5, 3], line), (0.5, 9.0));
    assert_eq!(nearest_part([-3, 4], line), (0.0, 25.0));
    assert_eq!(nearest_part([3, 4], [[0, 0], [0, 0]]), (0.0, 25.0));
}
