// SPDX-License-Identifier: GPL-2.0-only
use super::backing_color;

const DARK: [f32; 4] = [0.06, 0.07, 0.09, 1.0];
const LIGHT: [f32; 4] = [0.95, 0.95, 0.97, 1.0];

/// The theme gives its background and its text color, and a light theme has them the other way round.
#[test]
fn a_label_has_the_background_that_makes_it_readable_in_each_theme() {
    for theme in [[DARK, LIGHT], [LIGHT, DARK]] {
        assert_eq!(backing_color([0.95, 0.85, 0.35, 1.0], theme), DARK);
        assert_eq!(backing_color([0.1, 0.1, 0.4, 1.0], theme), LIGHT);
    }
}
