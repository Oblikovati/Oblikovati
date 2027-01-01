// SPDX-License-Identifier: GPL-2.0-only
//! The reach of a click on the arrow (#4405).
use super::distance_to_part;

#[test]
fn a_click_beside_the_arrow_has_its_distance_to_the_nearest_place() {
    let arrow = [[10, 10], [70, 10]];
    assert_eq!(distance_to_part(arrow, [40, 15]), 5.0);
    assert_eq!(distance_to_part(arrow, [73, 14]), 5.0);
    assert_eq!(distance_to_part([[3, 4]; 2], [0, 0]), 5.0);
}
