// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the place of the marking menu (#4430).
use super::kept_inside;

#[test]
fn a_menu_moves_only_on_the_side_without_space() {
    let kept = |corner| kept_inside(corner, [100., 200.], [800., 600.]);
    assert_eq!(kept([10., 20.]), [10., 20.]);
    assert_eq!(kept([-5., 20.]), [0., 20.]);
    assert_eq!(kept([750., 20.]), [700., 20.]);
    assert_eq!(kept([10., -5.]), [10., 0.]);
    assert_eq!(kept([10., 500.]), [10., 400.]);
    assert_eq!(kept_inside([9.; 2], [900.; 2], [800., 600.]), [0.; 2]);
}
