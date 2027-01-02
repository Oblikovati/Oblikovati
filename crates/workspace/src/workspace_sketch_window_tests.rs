// SPDX-License-Identifier: GPL-2.0-only
//! What a window on the sketch plane takes (#4429).

use super::*;

fn window(crossing: bool) -> SketchWindow {
    SketchWindow {
        corners: [[0., 0.], [4., 0.], [4., 2.], [0., 2.]],
        crossing,
        deflection: 0.001,
    }
}

#[test]
fn a_point_is_inside_for_both_directions_of_the_border() {
    let mut turned = window(false);
    assert!(turned.contains([1., 1.]) && !turned.contains([5., 1.]));
    turned.corners.reverse();
    assert!(turned.contains([1., 1.]) && !turned.contains([1., -0.1]));
}

#[test]
fn a_line_through_the_window_touches_it_and_one_beside_it_does_not() {
    let window = window(true);
    assert!(window.touches(&[[-1., 1.], [5., 1.]]), "no end is inside");
    assert!(window.touches(&[[1., 1.], [9., 9.]]), "one end is inside");
    assert!(!window.touches(&[[-1., 3.], [5., 3.]]));
    assert!(!window.touches(&[[5., -1.], [5., 3.]]));
}
