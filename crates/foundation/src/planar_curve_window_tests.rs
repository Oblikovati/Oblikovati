// SPDX-License-Identifier: GPL-2.0-only
//! The borders and the outline of a window agree.
use crate::PlanarWindow;

const TOL: f64 = 1e-9;

fn windows() -> [PlanarWindow; 2] {
    let (min, max) = ([-1.0, 2.0], [3.0, 5.0]);
    let (center, radius) = ([4.0, -2.0], 3.0);
    [
        PlanarWindow::Rectangle { min, max },
        PlanarWindow::Disc { center, radius },
    ]
}

#[test]
fn the_outline_is_on_the_borders() {
    for window in windows() {
        for curve in window.outline() {
            assert_eq!(
                curve.clip(&window.borders(), TOL),
                std::slice::from_ref(&curve)
            );
            let grown = window.scaled(0.5, [100.0, 100.0]);
            assert!(curve.clip(&grown.borders(), TOL).is_empty());
        }
    }
}

#[test]
fn a_scale_moves_the_borders_with_the_window() {
    let [rectangle, _] = windows();
    let expected = PlanarWindow::Rectangle {
        min: [8.0, 14.0],
        max: [16.0, 20.0],
    };
    assert_eq!(rectangle.scaled(2.0, [10.0, 10.0]), expected);
}
