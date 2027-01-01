// SPDX-License-Identifier: GPL-2.0-only
use super::uncovered;

#[test]
fn the_difference_of_the_two_backgrounds_gives_the_alpha_and_the_color() {
    assert_eq!(uncovered([0, 0, 0, 255], [255; 4]), [0; 4]);
    let solid = [10, 20, 30, 255];
    assert_eq!(uncovered(solid, solid), solid);
    let edge = uncovered([64, 0, 0, 255], [191, 127, 127, 255]);
    assert_eq!(edge, [127, 0, 0, 128]);
}
