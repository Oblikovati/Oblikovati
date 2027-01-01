// SPDX-License-Identifier: GPL-2.0-only
//! The distance to a triangle (#4405).
use super::*;

#[test]
fn the_nearest_place_is_in_the_triangle_or_on_its_border() {
    let triangle = [[0.0; 3], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0]];
    let gap = |at| distance_to_triangle(triangle, at);
    assert_eq!(gap([1.0, 1.0, 2.0]), 2.0);
    assert_eq!(gap([1.0, -3.0, 0.0]), 3.0);
    assert_eq!(gap([7.0, 0.0, 4.0]), 5.0);
}
